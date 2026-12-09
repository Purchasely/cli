# Purchasely CLI managed installer for Windows (Windows PowerShell 5.1 and PowerShell 7).
# Install:   irm https://cli.purchasely.io/install.ps1 | iex
# With a root: & ([scriptblock]::Create((irm https://cli.purchasely.io/install.ps1))) -Root 'D:\tools\purchasely'
# Also used by `purchasely update`: -Version, -Keep, -Root, -UpgradeOnly and -Log, as install.sh does.
# $SiteHost below is set by pack-release.sh: the public host of the release files.
# The file has no param block and no variable outside the script block: under `irm | iex` the text runs in
# the scope of the caller, and a param block or a variable there would reset the variables of that person.
# The param block is the one of the script block, and `@args` gives PowerShell the binding in a child scope.
# Layout under the root: bin\purchasely.exe (the launcher), current-version (the pointer),
# releases\{version}\ (one folder for each version), install.lock.
# The file is ASCII only: Windows PowerShell 5.1 reads a file without a BOM in the ANSI code page.
# A failure is a throw, never an exit: an exit would close the shell of a person who ran `irm | iex`.
# Only the test hook PURCHASELY_INSTALL_TEST_EXIT exits (with 99).
# The outer block sets the error preference before the binding of the inner one: a binding error (for example
# `-Keep -UpgradeOnly`) is then a terminating error and `-File` exits with 1, not 0. The preference is local to it.
& {
$ErrorActionPreference = 'Stop'
& {
param(
  [string]$Version = '',
  [string]$Keep = '',
  [string]$Root = '',
  [string]$Log = '',
  [switch]$UpgradeOnly
)
$SiteHost = ''
  $ErrorActionPreference = 'Stop'
  $ProgressPreference = 'SilentlyContinue'

  function Say($message) {
    if ($Log) { Add-Content -LiteralPath $Log -Value $message } else { Write-Host $message }
  }
  function Fail($message) { throw "purchasely install: $message" }

  # The version grammar of the installer and the launcher: a digit first, so `.` and `..` are no version.
  $VersionPattern = '^[0-9][0-9A-Za-z.-]*$'

  # The order of install.sh: numeric parts, then a release above its pre-releases, then the tags as strings.
  function Test-Newer($a, $b) {
    $ma, $pa = $a -split '-', 2
    $mb, $pb = $b -split '-', 2
    $xa = @($ma -split '\.')
    $xb = @($mb -split '\.')
    for ($i = 0; $i -lt [Math]::Max($xa.Count, $xb.Count); $i++) {
      $x = 0
      $y = 0
      if ($i -lt $xa.Count -and $xa[$i] -match '^\d+') { $x = [long]$Matches[0] }
      if ($i -lt $xb.Count -and $xb[$i] -match '^\d+') { $y = [long]$Matches[0] }
      if ($x -ne $y) { return ($x -gt $y) }
    }
    if ($pa -eq $pb) { return $false }
    if (-not $pa) { return $true }
    if (-not $pb) { return $false }
    return ([string]::CompareOrdinal($pa, $pb) -gt 0)
  }

  # WebClient takes https and file URLs on both PowerShell editions.
  function Get-File($url, $dest) {
    try {
      $client = New-Object Net.WebClient
      $client.DownloadFile($url, $dest)
    } catch {
      Fail "download failed from $SiteHost. Check your network, then run this again."
    }
  }

  function Stop-ForTest($point) {
    if ($env:PURCHASELY_INSTALL_TEST_EXIT -eq $point) { exit 99 }
  }

  function Get-FileSha256($path) { (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash }

  # One atomic step for a small file. PowerShell turns $null into '' for a string argument, and Replace
  # refuses an empty backup path: [NullString]::Value is the real null.
  function Write-Atomic($path, $text) {
    $tmp = "$path.tmp"
    [IO.File]::WriteAllText($tmp, $text, (New-Object Text.UTF8Encoding $false))
    if (Test-Path -LiteralPath $path) { [IO.File]::Replace($tmp, $path, [NullString]::Value) } else { [IO.File]::Move($tmp, $path) }
  }

  # The content of a pointer-like file when it holds a version, else ''. A missing or empty file is ''.
  function Read-Version($path) {
    if (-not (Test-Path -LiteralPath $path)) { return '' }
    $text = ([IO.File]::ReadAllText($path)).Trim()
    if ($text -match $VersionPattern) { return $text }
    return ''
  }

  function Add-UserPath($bin) {
    # CreateSubKey opens the key, and makes it for a profile that has none.
    $key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
    try {
      # Read without expanding, and write back as REG_EXPAND_SZ: a %VAR% entry of the person stays a %VAR%.
      $current = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
      $entries = @($current -split ';' | Where-Object { $_ })
      if (-not ($entries | Where-Object { $_.TrimEnd('\') -ieq $bin.TrimEnd('\') })) {
        $key.SetValue('Path', ((@($entries) + $bin) -join ';'), 'ExpandString')
        Add-Type -Namespace Purchasely -Name Env -MemberDefinition '[DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)] public static extern IntPtr SendMessageTimeout(IntPtr h, uint m, UIntPtr w, string l, uint f, uint t, out UIntPtr r);'
        $result = [UIntPtr]::Zero
        [void][Purchasely.Env]::SendMessageTimeout([IntPtr]0xffff, 0x1A, [UIntPtr]::Zero, 'Environment', 2, 5000, [ref]$result)
        Say 'open a new terminal if the command is not found'
      }
    } finally {
      $key.Dispose()
    }
    if (-not (@($env:Path -split ';') | Where-Object { $_.TrimEnd('\') -ieq $bin.TrimEnd('\') })) {
      # The same place as in the user PATH (the end): a new terminal and this one resolve the same command.
      $env:Path = (@($env:Path -split ';' | Where-Object { $_ }) + $bin) -join ';'
    }
  }

  $lockStream = $null
  $oldAutoUpdate = $env:PURCHASELY_DISABLE_AUTOUPDATE
  try {
    if (-not $SiteHost) { Fail 'this script has no host. Download it from the Purchasely CLI site.' }
    if (-not [Environment]::Is64BitOperatingSystem) { Fail 'unsupported system: a 64-bit Windows is required' }
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    if (-not $Root) { $Root = $env:PURCHASELY_INSTALL_ROOT }
    if (-not $Root) { $Root = Join-Path $env:LOCALAPPDATA 'purchasely\install' }
    # IsPathRooted accepts `D:tools` and `\tools`, which depend on a current directory: a drive or a UNC path only.
    if ($Root -notmatch '^([A-Za-z]:[\\/]|\\\\[^\\/]+[\\/][^\\/]+)') { Fail "the install root must be a full path (X:\... or \\server\share\...): $Root" }
    $Root = [IO.Path]::GetFullPath($Root)
    if ($Root.Length -gt 3) { $Root = $Root.TrimEnd('\') }
    $releases = Join-Path $Root 'releases'
    $bin = Join-Path $Root 'bin'
    $pointer = Join-Path $Root 'current-version'
    $launcher = Join-Path $bin 'purchasely.exe'
    $launcherOld = Join-Path $bin 'purchasely.old.exe'
    $launcherNew = Join-Path $bin 'purchasely.new.exe'
    # An earlier build wrote a previous-version file. It is not used any more: it is deleted when it is found.
    Remove-Item -LiteralPath (Join-Path $Root 'previous-version') -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force -Path $releases, $bin | Out-Null

    # (1) The lock: the OS frees it if this process dies. Wait up to 60 seconds for another install.
    $deadline = [DateTime]::UtcNow.AddSeconds(60)
    while (-not $lockStream) {
      try {
        $lockStream = [IO.File]::Open((Join-Path $Root 'install.lock'), 'OpenOrCreate', 'ReadWrite', 'None')
      } catch {
        # A held lock is a sharing violation. Any other failure waits as long, then shows its message.
        if ([DateTime]::UtcNow -gt $deadline) { Fail "another install is running, or the lock cannot be opened ($($_.Exception.Message))" }
        Start-Sleep -Milliseconds 500
      }
    }

    # (2) Repair what a stopped install can leave. Only a folder of this installer is deleted: `.{version}.partial`.
    Get-ChildItem -LiteralPath $releases -Directory -Force | Where-Object { $_.Name -match '^\.[0-9][0-9A-Za-z.-]*\.partial$' } | ForEach-Object {
      Remove-Item -LiteralPath $_.FullName -Recurse -Force
    }
    Remove-Item -LiteralPath $launcherNew -Force -ErrorAction SilentlyContinue
    if (-not (Test-Path -LiteralPath $launcher) -and (Test-Path -LiteralPath $launcherOld)) {
      Move-Item -LiteralPath $launcherOld -Destination $launcher
    }

    $work = Join-Path ([IO.Path]::GetTempPath()) ('purchasely-install-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $work | Out-Null
    try {
      # (3) The version, then the zip and its checksum.
      Get-File "$SiteHost/latest.json" (Join-Path $work 'latest.json')
      $latestJson = Get-Content -Raw -LiteralPath (Join-Path $work 'latest.json') | ConvertFrom-Json
      $latest = if ($latestJson.native) { [string]$latestJson.native } else { [string]$latestJson.version }
      $latest = $latest.TrimStart('v')
      $ver = if ($Version) { $Version.TrimStart('v') } else { $latest }
      if ($ver -notmatch $VersionPattern) { Fail "invalid version: '$ver'" }
      if ($ver -ne $latest) { Fail "only the latest version ($latest) is published on $SiteHost" }
      $zipName = "purchasely-$ver-windows-x64.zip"
      if (-not $latestJson.windows_x64 -or $latestJson.windows_x64.name -ne $zipName) {
        Fail "no Windows build of $ver is published on $SiteHost"
      }

      # An empty or damaged pointer is no version: the install goes on and writes a good one.
      $prev = Read-Version $pointer
      $rel = Join-Path $releases $ver
      if ($UpgradeOnly -and $prev -and -not (Test-Newer $ver $prev)) {
        Say "purchasely $prev is up to date"
        return
      }
      # A release folder is reused only when it holds every file of the zip that is used later.
      $present = $true
      foreach ($name in 'purchasely.exe', 'install.ps1', 'purchasely-launcher.exe') {
        if (-not (Test-Path -LiteralPath (Join-Path $rel $name) -PathType Leaf)) { $present = $false }
      }

      $env:PURCHASELY_DISABLE_AUTOUPDATE = '1'
      if (-not $present) {
        $zip = Join-Path $work $zipName
        Get-File "$SiteHost/$zipName" $zip
        Get-File "$SiteHost/SHA256SUMS" (Join-Path $work 'SHA256SUMS')
        $expected = ''
        foreach ($line in Get-Content -LiteralPath (Join-Path $work 'SHA256SUMS')) {
          if ($line -match '^([0-9a-fA-F]{64}) [ *](.+)$' -and $Matches[2] -eq $zipName) { $expected = $Matches[1] }
        }
        if (-not $expected -or (Get-FileSha256 $zip) -ne $expected) {
          Fail "checksum verification failed for $zipName. Nothing was installed."
        }
        # (4) Expand next to the release, smoke the exe, then rename: a release folder is always complete.
        $partial = Join-Path $releases ".$ver.partial"
        Expand-Archive -LiteralPath $zip -DestinationPath $partial
        $got = (& (Join-Path $partial 'purchasely.exe') --version | Out-String).Trim()
        if ($LASTEXITCODE -ne 0 -or $got -ne $ver) {
          Fail "smoke test failed: expected version $ver. Nothing was switched."
        }
        Stop-ForTest 'after_stage'
        if (Test-Path -LiteralPath $rel) {
          # An incomplete folder of this version may be the active one: it is never deleted. Only the files
          # that it lacks are copied from the verified stage. Each goes to <name>.tmp first and is then moved
          # to its name, so a stop never leaves a half-copied file under a real name.
          foreach ($file in Get-ChildItem -LiteralPath $partial -File) {
            $target = Join-Path $rel $file.Name
            if (-not (Test-Path -LiteralPath $target -PathType Leaf)) {
              Copy-Item -LiteralPath $file.FullName -Destination "$target.tmp" -Force
              Move-Item -LiteralPath "$target.tmp" -Destination $target -Force
            }
          }
          Remove-Item -LiteralPath $partial -Recurse -Force
          $got = (& (Join-Path $rel 'purchasely.exe') --version | Out-String).Trim()
          if ($LASTEXITCODE -ne 0 -or $got -ne $ver) {
            Fail "smoke test failed: expected version $ver. Nothing was switched."
          }
        } else {
          Move-Item -LiteralPath $partial -Destination $rel
        }
      } else {
        $got = (& (Join-Path $rel 'purchasely.exe') --version | Out-String).Trim()
        if ($LASTEXITCODE -ne 0 -or $got -ne $ver) {
          Fail "smoke test failed: expected version $ver. Nothing was switched."
        }
      }

      # (5) The launcher: copied beside the live one and checked, then put in place in one step, so bin\purchasely.exe
      # is never missing. A running exe can be renamed, not deleted: if Replace is refused, the live one stays.
      $newLauncher = Join-Path $rel 'purchasely-launcher.exe'
      $newHash = Get-FileSha256 $newLauncher
      if (-not (Test-Path -LiteralPath $launcher) -or (Get-FileSha256 $launcher) -ne $newHash) {
        Copy-Item -LiteralPath $newLauncher -Destination $launcherNew -Force
        if ((Get-FileSha256 $launcherNew) -ne $newHash) {
          Remove-Item -LiteralPath $launcherNew -Force -ErrorAction SilentlyContinue
          Fail 'the launcher copy does not match its source. Nothing was switched.'
        }
        try {
          if (Test-Path -LiteralPath $launcher) {
            # The live launcher becomes .old.exe, the backup that the repair step restores.
            [IO.File]::Replace($launcherNew, $launcher, $launcherOld)
            Remove-Item -LiteralPath $launcherOld -Force -ErrorAction SilentlyContinue
          } else {
            [IO.File]::Move($launcherNew, $launcher)
          }
        } catch {
          Remove-Item -LiteralPath $launcherNew -Force -ErrorAction SilentlyContinue
          if (-not (Test-Path -LiteralPath $launcher)) { Fail "the launcher cannot be put in place ($($_.Exception.Message))" }
          Say 'warning: the launcher is in use and was not replaced'
        }
      }

      # (6) The pointer: one atomic step decides the version.
      Write-Atomic $pointer "$ver`n"
      Stop-ForTest 'after_switch'

      # (7) Keep this version, -Keep and the newest other release (a manual rollback edits the pointer). Delete the older releases of
      # this installer (a version name that holds purchasely.exe) and leave every other folder. The exe goes
      # first, and a release whose exe cannot be deleted (in use) is left for the next install.
      $owned = @(Get-ChildItem -LiteralPath $releases -Directory -Force | Where-Object {
        $_.Name -match $VersionPattern -and (Test-Path -LiteralPath (Join-Path $_.FullName 'purchasely.exe'))
      })
      $newest = ''
      foreach ($dir in $owned) {
        if ($dir.Name -ne $ver -and (-not $newest -or (Test-Newer $dir.Name $newest))) { $newest = $dir.Name }
      }
      $owned | ForEach-Object {
        if (@($ver, $newest, $Keep) -contains $_.Name) { return }
        try {
          Remove-Item -LiteralPath (Join-Path $_.FullName 'purchasely.exe') -Force
        } catch { return }
        Remove-Item -LiteralPath $_.FullName -Recurse -Force -ErrorAction SilentlyContinue
      }

      # (8) The bin folder on the user PATH, by a fresh install only.
      if (-not $UpgradeOnly) { Add-UserPath $bin }
      Say "purchasely $ver installed"
    } finally {
      Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
  } catch {
    if ($Log) { Add-Content -LiteralPath $Log -Value $_.Exception.Message }
    throw
  } finally {
    $env:PURCHASELY_DISABLE_AUTOUPDATE = $oldAutoUpdate
    if ($lockStream) { $lockStream.Dispose() }
  }
} @args
} @args

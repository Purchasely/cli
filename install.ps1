# Purchasely CLI managed installer for Windows (Windows PowerShell 5.1 and PowerShell 7).
# Install:   irm https://cli.purchasely.io/install.ps1 | iex
# With a root: & ([scriptblock]::Create((irm https://cli.purchasely.io/install.ps1))) -Root 'D:\tools\purchasely'
# Also used by `purchasely update`: -Version, -Keep, -Root, -UpgradeOnly and -Log, as install.sh does.
# $SiteHost below is set by pack-release.sh: the public host of the release files.
# Layout under the root: bin\purchasely.exe (the launcher), current-version (the pointer),
# releases\{version}\ (one folder for each version), install.lock.
# The file is ASCII only: Windows PowerShell 5.1 reads a file without a BOM in the ANSI code page.
# A failure is a throw, never an exit: an exit would close the shell of a person who ran `irm | iex`.
# Only the test hook PURCHASELY_INSTALL_TEST_EXIT exits (with 99).
param(
  [string]$Version = '',
  [string]$Keep = '',
  [string]$Root = '',
  [string]$Log = '',
  [switch]$UpgradeOnly
)
$SiteHost = ''

& {
  param($Version, $Keep, $Root, $Log, $UpgradeOnly, $SiteHost)
  $ErrorActionPreference = 'Stop'
  $ProgressPreference = 'SilentlyContinue'

  function Say($message) {
    if ($Log) { Add-Content -LiteralPath $Log -Value $message } else { Write-Host $message }
  }
  function Fail($message) { throw "purchasely install: $message" }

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

  function Add-UserPath($bin) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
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
      $env:Path = "$bin;$env:Path"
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
    if (-not [IO.Path]::IsPathRooted($Root)) { Fail "the install root must be an absolute path: $Root" }
    $Root = [IO.Path]::GetFullPath($Root).TrimEnd('\')
    $releases = Join-Path $Root 'releases'
    $bin = Join-Path $Root 'bin'
    $pointer = Join-Path $Root 'current-version'
    $launcher = Join-Path $bin 'purchasely.exe'
    $launcherOld = Join-Path $bin 'purchasely.old.exe'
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

    # (2) Repair what a stopped install can leave.
    Get-ChildItem -LiteralPath $releases -Directory -Force -Filter '.*.partial' | ForEach-Object {
      Remove-Item -LiteralPath $_.FullName -Recurse -Force
    }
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
      if ($ver -notmatch '^[0-9][0-9A-Za-z.-]*$') { Fail "invalid version: '$ver'" }
      if ($ver -ne $latest) { Fail "only the latest version ($latest) is published on $SiteHost" }
      $zipName = "purchasely-$ver-windows-x64.zip"
      if (-not $latestJson.windows_x64 -or $latestJson.windows_x64.name -ne $zipName) {
        Fail "no Windows build of $ver is published on $SiteHost"
      }

      $prev = ''
      if (Test-Path -LiteralPath $pointer) {
        $prev = (Get-Content -Raw -LiteralPath $pointer).Trim()
        if ($prev -notmatch '^[0-9A-Za-z.-]+$') { $prev = '' }
      }
      $rel = Join-Path $releases $ver
      if ($UpgradeOnly -and $prev -and -not (Test-Newer $ver $prev)) {
        Say "purchasely $prev is up to date"
        return
      }
      $present = Test-Path -LiteralPath (Join-Path $rel 'purchasely.exe')
      if (-not $present -and (Test-Path -LiteralPath $rel)) {
        Fail "$rel exists but is incomplete. Remove it, then run this again."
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
        Move-Item -LiteralPath $partial -Destination $rel
      } else {
        $got = (& (Join-Path $rel 'purchasely.exe') --version | Out-String).Trim()
        if ($LASTEXITCODE -ne 0 -or $got -ne $ver) {
          Fail "smoke test failed: expected version $ver. Nothing was switched."
        }
      }

      # (5) The launcher: replaced only when its hash differs. A running exe can be renamed, not deleted.
      $newLauncher = Join-Path $rel 'purchasely-launcher.exe'
      if (-not (Test-Path -LiteralPath $launcher)) {
        Copy-Item -LiteralPath $newLauncher -Destination $launcher
      } elseif ((Get-FileSha256 $launcher) -ne (Get-FileSha256 $newLauncher)) {
        try {
          if (Test-Path -LiteralPath $launcherOld) { Remove-Item -LiteralPath $launcherOld -Force }
          Move-Item -LiteralPath $launcher -Destination $launcherOld
          Copy-Item -LiteralPath $newLauncher -Destination $launcher
          Remove-Item -LiteralPath $launcherOld -Force -ErrorAction SilentlyContinue
        } catch {
          if (-not (Test-Path -LiteralPath $launcher) -and (Test-Path -LiteralPath $launcherOld)) {
            Move-Item -LiteralPath $launcherOld -Destination $launcher
          }
          Say 'warning: the launcher is in use and was not replaced'
        }
      }

      # (6) The pointer: one atomic step decides the version. PowerShell turns $null into '' for a string
      # argument, and Replace refuses an empty backup path: [NullString]::Value is the real null.
      $tmp = "$pointer.tmp"
      [IO.File]::WriteAllText($tmp, "$ver`n", (New-Object Text.UTF8Encoding $false))
      if (Test-Path -LiteralPath $pointer) { [IO.File]::Replace($tmp, $pointer, [NullString]::Value) } else { [IO.File]::Move($tmp, $pointer) }
      Stop-ForTest 'after_switch'

      # (7) Keep this version, the previous one and -Keep. Delete the others, unless one is in use:
      # the exe goes first, and a release whose exe cannot be deleted is left for the next install.
      Get-ChildItem -LiteralPath $releases -Directory -Force | Where-Object { $_.Name -notlike '.*' } | ForEach-Object {
        if (@($ver, $prev, $Keep) -contains $_.Name) { return }
        try {
          $exe = Join-Path $_.FullName 'purchasely.exe'
          if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe -Force }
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
} $Version $Keep $Root $Log $UpgradeOnly $SiteHost

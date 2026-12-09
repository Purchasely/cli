# Acceptance of the Windows release, run by the windows-acceptance job of build.yml on windows-latest.
# -Out is the unpacked release-files artifact (the packed zip, SHA256SUMS, latest.json, install.ps1).
# -OldExe is a build of this source with a lower version and a fixture host (see the job), the image of an old install.
# The fixture is a local file:// folder. Each step names the install behavior or plan step that it proves.
param(
  [Parameter(Mandatory)][string]$Out,
  [Parameter(Mandatory)][string]$OldExe
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

function Assert($ok, $message) {
  if (-not $ok) { throw "acceptance failed: $message" }
  Write-Host "ok: $message"
}
function Pointer($root) { (Get-Content -Raw -LiteralPath "$root\current-version").Trim() }
function Launcher($root) { (& "$root\bin\purchasely.exe" --version | Out-String).Trim() }
# The raw entries of the user PATH (no %VAR% expansion), as the installer reads them.
function Get-UserPathEntries {
  $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment')
  if (-not $key) { return @() } # a profile without the key: an empty PATH
  try { return @(([string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')) -split ';' | Where-Object { $_ }) } finally { $key.Dispose() }
}

$Out = (Resolve-Path $Out).Path
$OldExe = (Resolve-Path $OldExe).Path
$work = Join-Path $env:RUNNER_TEMP 'acceptance'
Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $work | Out-Null
$oldVersion = '0.1.0'
$env:PURCHASELY_DISABLE_AUTOUPDATE = '1'

# A fixture folder with its own install.ps1 host. $mutate can change the folder first.
function New-Fixture($name, [scriptblock]$mutate = {}) {
  $dir = Join-Path $work $name
  New-Item -ItemType Directory -Path $dir | Out-Null
  Copy-Item "$Out\*" $dir -Recurse
  & $mutate $dir
  $url = ([Uri]$dir).AbsoluteUri
  $text = Get-Content -Raw -LiteralPath "$dir\install.ps1"
  $swapped = $text.Replace("`$SiteHost = 'https://cli.purchasely.io'", "`$SiteHost = '$url'")
  if ($swapped -eq $text) { throw 'install.ps1 has no packed host to replace' }
  [IO.File]::WriteAllText("$dir\install.ps1", $swapped)
  return $dir
}
$fixture = New-Fixture 'fixture'
$latestJson = Get-Content -Raw -LiteralPath "$fixture\latest.json" | ConvertFrom-Json
$new = if ($latestJson.native) { [string]$latestJson.native } else { [string]$latestJson.version }
$zip = "$fixture\purchasely-$new-windows-x64.zip"
Expand-Archive -LiteralPath $zip -DestinationPath "$work\zip"

# Runs install.ps1 of a fixture in a child process and returns its exit code. $hook is the test hook.
function Install($root, $hook = '', $dir = $fixture, $version = '') {
  $env:PURCHASELY_INSTALL_TEST_EXIT = $hook
  $extra = @()
  if ($version) { $extra = '-Version', $version }
  & pwsh -NoProfile -File "$dir\install.ps1" -Root $root @extra | Out-Host
  $code = $LASTEXITCODE
  $env:PURCHASELY_INSTALL_TEST_EXIT = ''
  return $code
}

# What an earlier install leaves: the old release, the launcher and the pointer.
function New-OldImage($root) {
  New-Item -ItemType Directory -Force -Path "$root\bin", "$root\releases\$oldVersion" | Out-Null
  Copy-Item $OldExe "$root\releases\$oldVersion\purchasely.exe"
  Copy-Item "$fixture\install.ps1" "$root\releases\$oldVersion\install.ps1"
  Copy-Item "$work\zip\purchasely-launcher.exe" "$root\bin\purchasely.exe"
  [IO.File]::WriteAllText("$root\current-version", "$oldVersion`n")
  Assert ((Launcher $root) -eq $oldVersion) "the old image runs $oldVersion through the launcher"
}

# --- 1. Install (behaviors 3, 4, 5, 6, 8) -------------------------------------------------------------
$root = Join-Path $env:SystemDrive 'ci root\purchasely'
$pathBefore = @(Get-UserPathEntries)
& ([scriptblock]::Create((Get-Content -Raw -LiteralPath "$fixture\install.ps1"))) -Root $root
Assert ((Pointer $root) -eq $new) "step 1: the pointer names $new, with a space in the root"
Assert ((Launcher $root) -eq $new) 'step 1: the launcher prints the version'
Assert ((Get-Command purchasely).Source -eq "$root\bin\purchasely.exe") 'step 1: purchasely is on PATH'
# The second bootstrap is the documented `irm | iex`: the text runs in the scope of the caller and must leave the
# variables of that scope alone. A script block is that scope here: PowerShell names are not case sensitive,
# so $Root there would shadow the $root of this script.
$kept = & {
  param($installRoot, $text)
  $Version = 'caller-version'
  $Root = 'caller-root'
  $Keep = 'caller-keep'
  $Log = 'caller-log'
  $env:PURCHASELY_INSTALL_ROOT = $installRoot
  Invoke-Expression $text
  Remove-Item Env:PURCHASELY_INSTALL_ROOT
  return ($Version -eq 'caller-version' -and $Root -eq 'caller-root' -and $Keep -eq 'caller-keep' -and $Log -eq 'caller-log')
} $root (Get-Content -Raw -LiteralPath "$fixture\install.ps1")
Assert (@($kept)[-1] -eq $true) 'step 1: the piped bootstrap leaves the variables of the caller'
$pathAfter = @(Get-UserPathEntries)
$binEntry = "$root\bin"
Assert (@($pathAfter | Where-Object { $_.TrimEnd('\') -ieq $binEntry }).Count -eq 1) 'step 1: the user PATH has one entry for the bin folder after two bootstraps'
Assert (@($pathBefore | Where-Object { $pathAfter -contains $_ }).Count -eq $pathBefore.Count) 'step 1: the entries that were on the user PATH are kept'
Assert ($pathAfter[-1] -ieq $binEntry) 'step 1: the bin folder is at the end of the user PATH, as in the process PATH'
Assert (@($env:Path -split ';')[-1] -ieq $binEntry) 'step 1: the process PATH has the bin folder at the end'
# A known nonzero exit code of the child passes through the launcher (a usage error is 2).
& "$root\releases\$new\purchasely.exe" no-such-command 2>$null | Out-Null
$directCode = $LASTEXITCODE
& "$root\bin\purchasely.exe" no-such-command 2>$null | Out-Null
Assert ($directCode -ne 0 -and $LASTEXITCODE -eq $directCode) "step 1: the launcher exits with the code of the child ($directCode)"

# --- 2. The same argv from each shell reaches the child (the launcher re-quotes) ------------------------
$env:PURCHASELY_API_KEY = 'k_fake_acceptance'
$exe = "$root\bin\purchasely.exe"
$apiArgs = @('api', 'POST', '/management/v1/applications/app_x/products', '--env', 'staging', '--dry-run')
function Test-DryBody($text, $shell) {
  $body = ($text | ConvertFrom-Json).body
  Assert ($body.name -eq 'a b' -and $body.q -eq '"x"' -and $body.e -eq '') "step 2: $shell passes --data unchanged"
}
$PSNativeCommandArgumentPassing = 'Standard'
$data = [ordered]@{ name = 'a b'; q = '"x"'; e = '' } | ConvertTo-Json -Compress
Test-DryBody ((& $exe @apiArgs --data $data 2>$null) | Out-String) 'pwsh 7'
$cmdFile = "$work\dry.cmd"
Set-Content -LiteralPath $cmdFile -Encoding Ascii -Value @"
@echo off
"$exe" api POST /management/v1/applications/app_x/products --env staging --dry-run --data "{\"name\":\"a b\",\"q\":\"\\\"x\\\"\",\"e\":\"\"}"
"@
Test-DryBody ((& cmd /c $cmdFile 2>$null) | Out-String) 'cmd'
# Windows PowerShell 5.1 drops the embedded quotes of a native argument: the documented way is a file.
[IO.File]::WriteAllText("$work\body.json", $data)
Test-DryBody ((& powershell -NoProfile -Command "& '$exe' api POST /management/v1/applications/app_x/products --env staging --dry-run --data '@$work\body.json'" 2>$null) | Out-String) 'powershell 5.1 with a file'
Remove-Item Env:PURCHASELY_API_KEY

# --- 3. Upgrade from the old image, found by the path of the exe (behaviors 1, 5, 6, 7) -----------------
# The old exe asks a local server for latest.json (its host is the fixture), then runs the install.ps1 of its release.
# run_installer waits for the installer, so the old exe is the running image during the install.
# A held handle on an even older release stands for a running process: the prune skips it.
$server = Start-Process python -ArgumentList '-m', 'http.server', '8765', '--bind', '127.0.0.1', '--directory', $fixture -PassThru -WindowStyle Hidden
try {
  for ($i = 0; $i -lt 30; $i++) {
    try { Invoke-WebRequest -UseBasicParsing http://127.0.0.1:8765/latest.json | Out-Null; break } catch { Start-Sleep -Milliseconds 500 }
  }
  $root3 = "$work\upgrade root"
  New-OldImage $root3
  New-Item -ItemType Directory -Path "$root3\releases\0.0.1" | Out-Null
  Copy-Item $OldExe "$root3\releases\0.0.1\purchasely.exe"
  $held = [IO.File]::Open("$root3\releases\0.0.1\purchasely.exe", 'Open', 'Read', 'None')
  $env:PURCHASELY_MANAGED_INSTALL_ROOT = ''
  & "$root3\releases\$oldVersion\purchasely.exe" update | Out-Host
  Assert ($LASTEXITCODE -eq 0) 'step 3: update exits 0'
  if ($new -match '^\d+\.\d+\.\d+$') {
    Assert ((Pointer $root3) -eq $new) 'step 3: the pointer is the new version'
  } else {
    # The updater takes a stable x.y.z only: a prerelease is skipped, and an explicit -Version installs it.
    Assert ((Pointer $root3) -eq $oldVersion) "step 3: update skips the prerelease $new"
    Assert ((Install $root3 '' $fixture $new) -eq 0) "step 3: install.ps1 -Version installs the prerelease $new"
    Assert ((Pointer $root3) -eq $new) 'step 3: the pointer is the prerelease'
  }
  Assert ((Launcher $root3) -eq $new) 'step 3: the launcher runs the new version'
  Assert (Test-Path "$root3\releases\$oldVersion\purchasely.exe") 'step 3: the old release is kept'
  Assert (Test-Path "$root3\releases\0.0.1\purchasely.exe") 'step 3: a release in use is not deleted'
  $held.Dispose()
  Assert ((Install $root3) -eq 0) 'step 3: the next install succeeds'
  Assert (-not (Test-Path "$root3\releases\0.0.1")) 'step 3: the next install deletes the release that was in use'
} finally {
  if ($held) { $held.Dispose() }
  Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
}

# --- 4. A stop after the stage (behaviors 2, 4) ---------------------------------------------------------
$root4 = "$work\r4"
New-OldImage $root4
New-Item -ItemType Directory -Force -Path "$root4\releases\.notes.partial" | Out-Null
Set-Content -LiteralPath "$root4\releases\.notes.partial\marker" -Value 'keep'
Assert ((Install $root4 'after_stage') -eq 99) 'step 4: the hook stops the install with 99'
Assert ((Launcher $root4) -eq $oldVersion) 'step 4: the old version still runs'
Assert (Test-Path "$root4\releases\.$new.partial") 'step 4: a partial folder is left'
Assert ((Install $root4) -eq 0) 'step 4: the next install completes'
Assert (-not (Test-Path "$root4\releases\.$new.partial")) 'step 4: the next install deletes the partial folder'
Assert (Test-Path "$root4\releases\.notes.partial\marker") 'step 4: a folder that is not a partial of a version is left'
Assert ((Launcher $root4) -eq $new) 'step 4: the new version runs'

# --- 5. A stop after the switch keeps the newest other release; the prune leaves what it does not own (6, 7) ---
$root5 = "$work\r5"
New-OldImage $root5
New-Item -ItemType Directory -Path "$root5\releases\0.0.1", "$root5\releases\notes", "$root5\releases\7.7.7-data" | Out-Null
Copy-Item $OldExe "$root5\releases\0.0.1\purchasely.exe"
Set-Content -LiteralPath "$root5\releases\notes\marker" -Value 'keep'
Set-Content -LiteralPath "$root5\releases\7.7.7-data\marker" -Value 'keep'
# A previous-version file of an earlier build names an older release: it is ignored and deleted.
Set-Content -LiteralPath "$root5\previous-version" -Value '0.0.1'
Assert ((Install $root5 'after_switch') -eq 99) 'step 5: the hook stops the install with 99'
Assert ((Launcher $root5) -eq $new) 'step 5: the new version runs'
Assert (Test-Path "$root5\releases\0.0.1") 'step 5: the prune did not run yet'
Assert ((Install $root5) -eq 0) 'step 5: the next install completes'
Assert (Test-Path "$root5\releases\$oldVersion\purchasely.exe") 'step 5: the rerun keeps the newest other release (rollback)'
Assert (-not (Test-Path "$root5\releases\0.0.1")) 'step 5: the rerun deletes an older third release'
Assert (-not (Test-Path "$root5\previous-version")) 'step 5: a previous-version file is deleted'
# A manual rollback: the pointer names the kept release, and the launcher runs it.
[IO.File]::WriteAllText("$root5\current-version", "$oldVersion`n")
Assert ((Launcher $root5) -eq $oldVersion) 'step 5: writing the kept version into the pointer rolls back'
Assert ((Test-Path "$root5\releases\notes\marker") -and (Test-Path "$root5\releases\7.7.7-data\marker")) 'step 5: a folder without a version exe is not deleted'

# --- 6. A second install waits for the lock (behavior 1) ------------------------------------------------
$root6 = "$work\r6"
New-Item -ItemType Directory -Path $root6 | Out-Null
$lock = [IO.File]::Open("$root6\install.lock", 'OpenOrCreate', 'ReadWrite', 'None')
try {
  $second = Start-Process pwsh -ArgumentList '-NoProfile', '-File', "$fixture\install.ps1", '-Root', $root6 -PassThru -WindowStyle Hidden
  $null = $second.Handle # a cached handle keeps ExitCode readable after the exit
  Start-Sleep -Seconds 5
  Assert (-not $second.HasExited) 'step 6: the second install waits while the lock is held'
  Assert (-not (Test-Path "$root6\current-version")) 'step 6: it changed nothing yet'
} finally {
  $lock.Dispose()
}
Assert ($second.WaitForExit(120000)) 'step 6: the second install ends after the lock is free'
Assert ($second.ExitCode -eq 0 -and (Pointer $root6) -eq $new) 'step 6: it completed'

# --- 7. A bad checksum stops the install before the switch (behavior 3) ---------------------------------
$bad = New-Fixture 'bad' { param($dir) Add-Content -LiteralPath "$dir\purchasely-$new-windows-x64.zip" -Value 'x' }
$root7 = "$work\r7"
New-OldImage $root7
Assert ((Install $root7 '' $bad) -ne 0) 'step 7: the install fails'
Assert ((Pointer $root7) -eq $oldVersion) 'step 7: the pointer did not change'
Assert (-not (Test-Path "$root7\releases\$new")) 'step 7: no release folder was made'

# --- 8. The credentials file is owner only, with and without a permissive XDG_CONFIG_HOME ----------------
$me = [Security.Principal.WindowsIdentity]::GetCurrent().Name
function Test-Credentials($configHome, $label) {
  $stored = ''
  # The label names the login in a message: a message never holds the key.
  $logins = [ordered]@{ initial = 'sk_acceptance_first'; rotated = 'sk_acceptance_rotated' }
  foreach ($step in $logins.Keys) {
    $key = $logins[$step]
    $key | & $exe auth login --env staging --output json | Out-Null
    Assert ($LASTEXITCODE -eq 0) "step 8: auth login works ($label)"
    $dir = Join-Path $configHome 'purchasely'
    $file = Get-ChildItem -LiteralPath $dir -Filter 'credentials*' -File | Select-Object -First 1
    Assert ($null -ne $file) "step 8: a credentials file exists ($label)"
    icacls $file.FullName | Out-Host
    $access = @((Get-Acl -LiteralPath $file.FullName).Access)
    Assert ($access.Count -eq 1 -and $access[0].IdentityReference.Value -eq $me) "step 8: only the owner can open the file ($label)"
    Assert (-not (Get-ChildItem -LiteralPath $dir -Filter '*.tmp' -Force)) "step 8: no .tmp file is left ($label)"
    # The hash of the file is compared and never printed: the second login must change the stored credential.
    $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $file.FullName).Hash
    Assert ($hash -ne $stored) "step 8: the stored credential changed with the $step login ($label)"
    $stored = $hash
  }
}
Test-Credentials $env:APPDATA 'default folder'
$shared = "$work\shared-config"
New-Item -ItemType Directory -Path $shared | Out-Null
icacls $shared /grant 'Everyone:(OI)(CI)R' | Out-Null
Assert ($LASTEXITCODE -eq 0) 'step 8: the grant to Everyone on the parent folder worked'
Assert (@((Get-Acl -LiteralPath $shared).Access | Where-Object { $_.IdentityReference.Value -like '*Everyone' -and $_.AccessControlType -eq 'Allow' }).Count -ge 1) 'step 8: the parent folder is readable by Everyone'
$env:XDG_CONFIG_HOME = $shared
Test-Credentials $shared 'XDG_CONFIG_HOME readable by Everyone'
Remove-Item Env:XDG_CONFIG_HOME
# --- 9. A changed launcher is replaced by one step, and the repair cases (behaviors 4, 5, 6) -------------
$root9 = "$work\r9"
New-OldImage $root9
[IO.File]::WriteAllBytes("$root9\bin\purchasely.exe", [byte[]]([IO.File]::ReadAllBytes("$work\zip\purchasely-launcher.exe") + [byte]0))
Assert ((Install $root9) -eq 0) 'step 9: the install with a different launcher succeeds'
Assert ((Get-FileHash "$root9\bin\purchasely.exe").Hash -eq (Get-FileHash "$work\zip\purchasely-launcher.exe").Hash) 'step 9: the launcher is the one of the release'
Assert (-not (Test-Path "$root9\bin\purchasely.new.exe") -and -not (Test-Path "$root9\bin\purchasely.old.exe")) 'step 9: no staged or backup launcher is left'
Assert ((Launcher $root9) -eq $new) 'step 9: the launcher runs the new version'
# An empty pointer is no version: the install repairs it.
New-Item -ItemType File -Force -Path "$root9\current-version" | Out-Null
Assert ((Install $root9) -eq 0) 'step 9: the install repairs an empty pointer'
Assert ((Pointer $root9) -eq $new) 'step 9: the pointer is written again'
# A release folder without its install.ps1 is expanded again from the verified zip.
Remove-Item -LiteralPath "$root9\releases\$new\install.ps1"
Set-Content -LiteralPath "$root9\releases\$new\keep.txt" -Value 'keep'
Assert ((Install $root9) -eq 0) 'step 9: the install repairs a release without install.ps1'
Assert (Test-Path "$root9\releases\$new\install.ps1") 'step 9: install.ps1 is back in the release'
Assert (Test-Path "$root9\releases\$new\keep.txt") 'step 9: the release folder was not deleted, only the missing file was copied'
# A binding error is a failure: -Keep takes a value, so -Keep -UpgradeOnly is refused with a nonzero exit.
$env:PURCHASELY_INSTALL_TEST_EXIT = ''
& pwsh -NoProfile -File "$fixture\install.ps1" -Root "$work\r9b" -Keep -UpgradeOnly 2>$null | Out-Null
Assert ($LASTEXITCODE -ne 0) 'step 9: a binding error exits with a nonzero code'
Assert (-not (Test-Path "$work\r9b")) 'step 9: nothing was made for it'
# A root that depends on a current directory is refused before anything is written.
Assert ((Install 'C:relative-root') -ne 0) 'step 9: a drive-relative root is refused'
Assert (-not (Test-Path 'C:relative-root')) 'step 9: nothing was made for it'

# --- 10. A fresh bootstrap through Windows PowerShell 5.1 (behaviors 4, 5, 8) --------------------------------
$root10 = "$work\r10"
$env:PURCHASELY_INSTALL_ROOT = $root10
& powershell -NoProfile -Command "Get-Content -Raw -LiteralPath '$fixture\install.ps1' | Invoke-Expression" | Out-Host
$code10 = $LASTEXITCODE
Remove-Item Env:PURCHASELY_INSTALL_ROOT
Assert ($code10 -eq 0) 'step 10: the bootstrap in Windows PowerShell 5.1 succeeds'
Assert ((Pointer $root10) -eq $new -and (Launcher $root10) -eq $new) 'step 10: the launcher runs the new version'
Assert (@(Get-UserPathEntries | Where-Object { $_.TrimEnd('\') -ieq "$root10\bin" }).Count -eq 1) 'step 10: the user PATH has one entry for the root'
Write-Host 'acceptance passed'
# A negative test above leaves its code in $LASTEXITCODE, and the step takes that code as its own.
exit 0

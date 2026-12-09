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
function Install($root, $hook = '', $dir = $fixture) {
  $env:PURCHASELY_INSTALL_TEST_EXIT = $hook
  & pwsh -NoProfile -File "$dir\install.ps1" -Root $root | Out-Host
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
& ([scriptblock]::Create((Get-Content -Raw -LiteralPath "$fixture\install.ps1"))) -Root $root
Assert ((Pointer $root) -eq $new) "step 1: the pointer names $new, with a space in the root"
Assert ((Launcher $root) -eq $new) 'step 1: the launcher prints the version'
Assert ((Get-Command purchasely).Source -eq "$root\bin\purchasely.exe") 'step 1: purchasely is on PATH'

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
  Assert ((Pointer $root3) -eq $new) 'step 3: the pointer is the new version'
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
Assert ((Install $root4 'after_stage') -eq 99) 'step 4: the hook stops the install with 99'
Assert ((Launcher $root4) -eq $oldVersion) 'step 4: the old version still runs'
Assert (Test-Path "$root4\releases\.$new.partial") 'step 4: a partial folder is left'
Assert ((Install $root4) -eq 0) 'step 4: the next install completes'
Assert (-not (Test-Path "$root4\releases\.$new.partial")) 'step 4: the next install deletes the partial folder'
Assert ((Launcher $root4) -eq $new) 'step 4: the new version runs'

# --- 5. A stop after the switch (behaviors 6, 7) --------------------------------------------------------
$root5 = "$work\r5"
New-OldImage $root5
Assert ((Install $root5 'after_switch') -eq 99) 'step 5: the hook stops the install with 99'
Assert ((Launcher $root5) -eq $new) 'step 5: the new version runs'
Assert (Test-Path "$root5\releases\$oldVersion") 'step 5: the prune did not run yet'
Assert ((Install $root5) -eq 0) 'step 5: the next install completes'
Assert (-not (Test-Path "$root5\releases\$oldVersion")) 'step 5: the next install cleans up'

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
  foreach ($key in 'sk_acceptance_first', 'sk_acceptance_rotated') {
    $key | & $exe auth login --env staging --output json | Out-Null
    Assert ($LASTEXITCODE -eq 0) "step 8: auth login works ($label)"
    $dir = Join-Path $configHome 'purchasely'
    $file = Get-ChildItem -LiteralPath $dir -Filter 'credentials*' -File | Select-Object -First 1
    Assert ($null -ne $file) "step 8: a credentials file exists ($label)"
    icacls $file.FullName | Out-Host
    $access = @((Get-Acl -LiteralPath $file.FullName).Access)
    Assert ($access.Count -eq 1 -and $access[0].IdentityReference.Value -eq $me) "step 8: only the owner can open the file ($label)"
    Assert (-not (Get-ChildItem -LiteralPath $dir -Filter '*.tmp' -Force)) "step 8: no .tmp file is left ($label)"
  }
}
Test-Credentials $env:APPDATA 'default folder'
$shared = "$work\shared-config"
New-Item -ItemType Directory -Path $shared | Out-Null
icacls $shared /grant 'Everyone:(OI)(CI)R' | Out-Null
$env:XDG_CONFIG_HOME = $shared
Test-Credentials $shared 'XDG_CONFIG_HOME readable by Everyone'
Remove-Item Env:XDG_CONFIG_HOME
Write-Host 'acceptance passed'

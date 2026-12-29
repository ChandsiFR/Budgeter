#Requires -Version 5.1
# End-to-end check for install.ps1: runs it from another directory, verifies
# the installed copies, shortcuts, PATH command, running-app replacement and
# a build failure. Never touches the live budget (uses BUDGETER_DATA temp).
$ErrorActionPreference = 'Stop'

$repo = Split-Path -Parent $PSScriptRoot
$installer = Join-Path $repo 'install.ps1'

function Assert-True([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw "FAIL: $Message" }
    Write-Host "ok - $Message"
}

function Invoke-Installer([string]$ScriptPath = $installer) {
    Push-Location -LiteralPath $env:TEMP
    $previous = $ErrorActionPreference
    # Windows PowerShell 5.1 turns redirected native stderr into ErrorRecords;
    # keep them as data so cargo's progress output does not abort the check.
    $ErrorActionPreference = 'Continue'
    try {
        $output = & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $ScriptPath 2>&1
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previous
        Pop-Location
    }
    return @{ Code = $code; Output = ($output | Out-String) }
}

if (-not (Test-Path -LiteralPath $installer)) {
    throw "FAIL: missing install.ps1 at $installer"
}

$built = Join-Path $repo 'target\release\budgeter.exe'
$dist = Join-Path $repo 'dist\Budgeter.exe'
$installExe = Join-Path $env:LOCALAPPDATA 'Programs\Budgeter\Budgeter.exe'
$commandExe = Join-Path $env:USERPROFILE '.cargo\bin\budgeter.exe'
$desktopLink = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Budgeter.lnk'
$startLink = Join-Path ([Environment]::GetFolderPath('Programs')) 'Budgeter.lnk'

# 1. First install, invoked from %TEMP% instead of the repo folder.
$first = Invoke-Installer
if ($first.Code -ne 0) { Write-Host $first.Output; throw "FAIL: install.ps1 exited $($first.Code)" }
Assert-True ($first.Code -eq 0) 'first install exits 0'

foreach ($path in @($built, $dist, $installExe, $commandExe)) {
    Assert-True (Test-Path -LiteralPath $path) "exists: $path"
}
$hashes = @($built, $dist, $installExe, $commandExe) |
    ForEach-Object { (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash } |
    Sort-Object -Unique
Assert-True ($hashes.Count -eq 1) 'built, dist, installed and command exe are byte-identical'

$shell = New-Object -ComObject WScript.Shell
foreach ($link in @($desktopLink, $startLink)) {
    Assert-True (Test-Path -LiteralPath $link) "shortcut exists: $link"
    $sc = $shell.CreateShortcut($link)
    Assert-True ($sc.TargetPath -ieq $installExe) "shortcut targets installed exe: $link"
    Assert-True ($sc.WorkingDirectory -ieq (Split-Path -Parent $installExe)) "shortcut working dir: $link"
    Assert-True ($sc.IconLocation -like "$installExe,*") "shortcut uses app icon: $link"
    Assert-True ($sc.Description -eq 'Budgeter - simple monthly budget') "shortcut description: $link"
}

$cmd = Get-Command budgeter -ErrorAction SilentlyContinue
Assert-True ($null -ne $cmd -and $cmd.Source -ieq $commandExe) "budgeter resolves on PATH to $commandExe"
Assert-True ((Get-ChildItem -LiteralPath (Split-Path -Parent $installExe) -Filter '*.exe').Count -eq 1) 'install folder holds only Budgeter.exe'

# 2. Start the app via `budgeter` from a temp working directory with temp data.
$tmp = Join-Path $env:TEMP ('budgeter-install-check-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
$oldData = $env:BUDGETER_DATA
$env:BUDGETER_DATA = Join-Path $tmp 'budget.json'
$proc = $null
try {
    $proc = Start-Process -FilePath $cmd.Source -WorkingDirectory $tmp -PassThru
    $deadline = (Get-Date).AddSeconds(10)
    $title = ''
    while ((Get-Date) -lt $deadline) {
        if ($proc.HasExited) { break }
        $proc.Refresh()
        $title = $proc.MainWindowTitle
        if ($title -eq 'Budgeter') { break }
        Start-Sleep -Milliseconds 250
    }
    Assert-True (-not $proc.HasExited) 'budgeter command starts the app'
    Assert-True ($title -eq 'Budgeter') "app window title is Budgeter (got '$title')"
    Start-Sleep -Milliseconds 500
    Assert-True (Test-Path -LiteralPath $env:BUDGETER_DATA) 'app used BUDGETER_DATA temp file'

    # 3. Second install while the installed app is running: it must close it and refresh copies.
    $second = Invoke-Installer
    if ($second.Code -ne 0) { Write-Host $second.Output; throw "FAIL: second install exited $($second.Code)" }
    Assert-True ($second.Code -eq 0) 'second install (while app runs) exits 0'
    Assert-True ($proc.HasExited) 'running app was closed by the installer'
    $hashes2 = @($built, $dist, $installExe, $commandExe) |
        ForEach-Object { (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash } |
        Sort-Object -Unique
    Assert-True ($hashes2.Count -eq 1) 'second install keeps all copies identical'
    $sc = $shell.CreateShortcut($startLink)
    Assert-True ($sc.TargetPath -ieq $installExe) 'start menu shortcut still targets installed exe'
} finally {
    if ($proc -and -not $proc.HasExited) {
        [void]$proc.CloseMainWindow()
        if (-not $proc.WaitForExit(6000)) { $proc.Kill(); [void]$proc.WaitForExit(3000) }
    }
    if ($null -eq $oldData) { Remove-Item Env:BUDGETER_DATA -ErrorAction SilentlyContinue } else { $env:BUDGETER_DATA = $oldData }
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

# 4. A failing build must exit non-zero and leave the installed copy untouched.
$before = (Get-FileHash -LiteralPath $installExe -Algorithm SHA256).Hash
$fakeBin = Join-Path $env:TEMP ('budgeter-fake-cargo-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $fakeBin | Out-Null
Set-Content -LiteralPath (Join-Path $fakeBin 'cargo.cmd') -Value "@echo fake cargo failure 1>&2`r`n@exit /b 3`r`n" -Encoding ASCII
$oldPath = $env:PATH
try {
    $env:PATH = "$fakeBin;$oldPath"
    $failed = Invoke-Installer
    Assert-True ($failed.Code -ne 0) 'failed build exits non-zero'
    Assert-True (($failed.Output -match 'cargo') -or ($failed.Output -match 'build')) 'failed build explains the cargo/build problem'
    Assert-True ((Get-FileHash -LiteralPath $installExe -Algorithm SHA256).Hash -eq $before) 'failed build leaves installed exe untouched'
} finally {
    $env:PATH = $oldPath
    Remove-Item -LiteralPath $fakeBin -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host 'install smoke check passed'

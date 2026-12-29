#Requires -Version 5.1
# End-to-end check for install.ps1: runs it from another directory, verifies
# the installed copies, shortcuts, PATH command, running-app replacement,
# failure modes and a process that refuses to close. Never touches the live
# budget (uses BUDGETER_DATA temp).
$ErrorActionPreference = 'Stop'

$repo = Split-Path -Parent $PSScriptRoot
$installer = Join-Path $repo 'install.ps1'
$psExe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'

function Assert-True([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw "FAIL: $Message" }
    Write-Host "ok - $Message"
}

function Invoke-Installer {
    param(
        [string]$ScriptPath = $installer,
        [string]$PathOverride
    )
    Push-Location -LiteralPath $env:TEMP
    $previous = $ErrorActionPreference
    $oldPath = $env:PATH
    # Windows PowerShell 5.1 turns redirected native stderr into ErrorRecords;
    # keep them as data so cargo's progress output does not abort the check.
    $ErrorActionPreference = 'Continue'
    try {
        if ($PathOverride) { $env:PATH = $PathOverride }
        $output = & $psExe -NoProfile -ExecutionPolicy Bypass -File $ScriptPath 2>&1
        $code = $LASTEXITCODE
    } finally {
        $env:PATH = $oldPath
        $ErrorActionPreference = $previous
        Pop-Location
    }
    return @{ Code = $code; Output = ($output | Out-String) }
}

function Get-ShortcutInfo([string]$LinkPath) {
    $shell = $null
    $shortcut = $null
    try {
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut($LinkPath)
        return [pscustomobject]@{
            TargetPath       = $shortcut.TargetPath
            WorkingDirectory = $shortcut.WorkingDirectory
            IconLocation     = $shortcut.IconLocation
            Description      = $shortcut.Description
            WindowStyle      = $shortcut.WindowStyle
        }
    } finally {
        if ($shortcut) { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($shortcut) }
        if ($shell) { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell) }
    }
}

function Start-App([string]$ExePath, [string]$WorkDir) {
    $p = Start-Process -FilePath $ExePath -WorkingDirectory $WorkDir -PassThru
    $deadline = (Get-Date).AddSeconds(10)
    $title = ''
    while ((Get-Date) -lt $deadline) {
        if ($p.HasExited) { break }
        $p.Refresh()
        $title = $p.MainWindowTitle
        if ($title -eq 'Budgeter') { break }
        Start-Sleep -Milliseconds 250
    }
    return @{ Proc = $p; Title = $title }
}

function Stop-App($Process) {
    if ($Process -and -not $Process.HasExited) {
        [void]$Process.CloseMainWindow()
        if (-not $Process.WaitForExit(6000)) {
            $Process.Kill()
            [void]$Process.WaitForExit(3000)
        }
    }
}

if (-not (Test-Path -LiteralPath $installer)) {
    throw "FAIL: missing install.ps1 at $installer"
}

$built = Join-Path $repo 'target\release\budgeter.exe'
$builtServer = Join-Path $repo 'target\release\budgeter-server.exe'
$dist = Join-Path $repo 'dist\Budgeter.exe'
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\Budgeter'
$installExe = Join-Path $installDir 'Budgeter.exe'
$serverExe = Join-Path $installDir 'budgeter-server.exe'
$commandExe = Join-Path $env:USERPROFILE '.cargo\bin\budgeter.exe'
$desktop = [Environment]::GetFolderPath('Desktop')
$programs = [Environment]::GetFolderPath('Programs')
$startup = [Environment]::GetFolderPath('Startup')
$desktopLink = Join-Path $desktop 'Budgeter.lnk'
$startLink = Join-Path $programs 'Budgeter.lnk'
$startupLink = Join-Path $startup 'Budgeter Server.lnk'

$cargoToml = Get-Content -LiteralPath (Join-Path $repo 'Cargo.toml') -Raw
if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    throw 'FAIL: could not read version from Cargo.toml'
}
$version = $Matches[1]

function Get-ArtifactSnapshot {
    $snapshot = [ordered]@{}
    foreach ($path in @($built, $builtServer, $dist, $installExe, $serverExe, $commandExe, $desktopLink, $startLink, $startupLink)) {
        if (Test-Path -LiteralPath $path) {
            $snapshot[$path] = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
        } else {
            $snapshot[$path] = 'missing'
        }
    }
    return $snapshot
}

function Assert-SnapshotUnchanged($Before, $After, [string]$Message) {
    foreach ($key in $Before.Keys) {
        Assert-True ($Before[$key] -eq $After[$key]) "$Message ($key)"
    }
}

function Assert-BothShortcuts {
    foreach ($link in @($desktopLink, $startLink)) {
        Assert-True (Test-Path -LiteralPath $link) "shortcut exists: $link"
        $sc = Get-ShortcutInfo $link
        Assert-True ($sc.TargetPath -ieq $installExe) "shortcut targets installed exe: $link"
        Assert-True ($sc.WorkingDirectory -ieq $installDir) "shortcut working dir: $link"
        Assert-True ($sc.IconLocation -like "$installExe,*") "shortcut uses app icon: $link"
        Assert-True ($sc.Description -eq 'Budgeter - simple monthly budget') "shortcut description: $link"
    }
    foreach ($folder in @($desktop, $programs)) {
        $links = @(Get-ChildItem -LiteralPath $folder -Filter 'Budgeter*.lnk' -ErrorAction SilentlyContinue)
        Assert-True ($links.Count -eq 1) "exactly one Budgeter shortcut in $folder"
    }
}

function Assert-StartupShortcut {
    Assert-True (Test-Path -LiteralPath $startupLink) "startup shortcut exists: $startupLink"
    $sc = Get-ShortcutInfo $startupLink
    Assert-True ($sc.TargetPath -ieq $serverExe) 'startup shortcut targets the companion server'
    Assert-True ($sc.WorkingDirectory -ieq $installDir) 'startup shortcut working dir'
    Assert-True ($sc.Description -eq 'Budgeter phone companion server') 'startup shortcut description'
    Assert-True ($sc.WindowStyle -eq 7) 'startup shortcut is minimized'
}

function Assert-ServerHealthy {
    $health = Invoke-WebRequest -Uri 'http://127.0.0.1:3917/healthz' -UseBasicParsing -TimeoutSec 5
    Assert-True ($health.StatusCode -eq 200 -and $health.Content.Trim() -eq 'ok') 'companion healthz answers ok'
    $page = Invoke-WebRequest -Uri 'http://127.0.0.1:3917/budgeter/' -UseBasicParsing -TimeoutSec 5
    Assert-True ($page.StatusCode -eq 200 -and $page.Content -match 'Budgeter') 'phone page answers (read-only GET)'
    $servers = @(Get-Process -Name 'budgeter-server' -ErrorAction SilentlyContinue)
    Assert-True ($servers.Count -ge 1) 'budgeter-server process is running'
}

# 1. First install, invoked from %TEMP% instead of the repo folder.
$first = Invoke-Installer
if ($first.Code -ne 0) { Write-Host $first.Output; throw "FAIL: install.ps1 exited $($first.Code)" }
Assert-True ($first.Code -eq 0) 'first install exits 0'
Assert-True ($first.Output -match [regex]::Escape("Budgeter $version is installed")) "summary prints the version ($version)"

foreach ($path in @($built, $dist, $installExe, $commandExe, $builtServer, $serverExe)) {
    Assert-True (Test-Path -LiteralPath $path) "exists: $path"
}
$hashes = @($built, $dist, $installExe, $commandExe) |
    ForEach-Object { (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash } |
    Sort-Object -Unique
Assert-True ($hashes.Count -eq 1) 'built, dist, installed and command exe are byte-identical'

Assert-BothShortcuts
Assert-StartupShortcut
$exeNames = @(Get-ChildItem -LiteralPath $installDir -Filter '*.exe' | ForEach-Object { $_.Name } | Sort-Object)
Assert-True (($exeNames -join ',') -eq 'Budgeter.exe,budgeter-server.exe') 'install folder holds Budgeter.exe and budgeter-server.exe'
$cmd = Get-Command budgeter -ErrorAction SilentlyContinue
Assert-True ($null -ne $cmd -and $cmd.Source -ieq $commandExe) "budgeter resolves on PATH to $commandExe"
Assert-ServerHealthy

# Optional: when Tailscale is available, the installer publishes /budgeter only.
if (Get-Command tailscale -ErrorAction SilentlyContinue) {
    $statusOutput = & tailscale serve status 2>&1 | Out-String
    if ($LASTEXITCODE -eq 0) {
        Assert-True ($statusOutput -match '/budgeter') 'tailscale serve has a /budgeter handler'
        Assert-True ($statusOutput -match '127\.0\.0\.1:3917') 'tailscale /budgeter targets the companion port'
    } else {
        Write-Host 'skip - tailscale serve status unavailable'
    }
}

# 2. Start the app via `budgeter` from a temp working directory with temp data.
$tmp = Join-Path $env:TEMP ('budgeter-install-check-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null
$oldData = $env:BUDGETER_DATA
$env:BUDGETER_DATA = Join-Path $tmp 'budget.json'
$proc = $null
$stubborn = $null
try {
    $started = Start-App -ExePath $cmd.Source -WorkDir $tmp
    $proc = $started.Proc
    Assert-True (-not $proc.HasExited) 'budgeter command starts the app'
    Assert-True ($started.Title -eq 'Budgeter') "app window title is Budgeter (got '$($started.Title)')"
    Start-Sleep -Milliseconds 500
    Assert-True (Test-Path -LiteralPath $env:BUDGETER_DATA) 'app used BUDGETER_DATA temp file'

    # 3. Second install while the installed app is running: it must close it and refresh copies.
    # Remove the temp budget first: a correctly started installed server must
    # use the real default data path, never this caller's BUDGETER_DATA.
    Remove-Item -LiteralPath $env:BUDGETER_DATA -Force -ErrorAction SilentlyContinue
    $second = Invoke-Installer
    if ($second.Code -ne 0) { Write-Host $second.Output; throw "FAIL: second install exited $($second.Code)" }
    Assert-True ($second.Code -eq 0) 'second install (while app runs) exits 0'
    Assert-True ($proc.HasExited) 'running app was closed by the installer'
    $hashes2 = @($built, $dist, $installExe, $commandExe) |
        ForEach-Object { (Get-FileHash -LiteralPath $_ -Algorithm SHA256).Hash } |
        Sort-Object -Unique
    Assert-True ($hashes2.Count -eq 1) 'second install keeps all copies identical'
    Assert-BothShortcuts
    Assert-StartupShortcut
    Assert-ServerHealthy
    Assert-True (-not (Test-Path -LiteralPath $env:BUDGETER_DATA)) 'installed server ignores caller BUDGETER_DATA override'

    # 4. Caller redirects stderr with ErrorActionPreference=Stop: install must stay safe.
    $wrapper = Join-Path $tmp 'stderr-check.ps1'
    $wrapperBody = @'
$ErrorActionPreference = 'Stop'
& '__INSTALLER__' 2>&1 | ForEach-Object { "$_" } | Out-Null
exit $LASTEXITCODE
'@
    $wrapperBody = $wrapperBody.Replace('__INSTALLER__', $installer.Replace("'", "''"))
    Set-Content -LiteralPath $wrapper -Value $wrapperBody -Encoding UTF8
    $wrapperOutput = & $psExe -NoProfile -ExecutionPolicy Bypass -File $wrapper 2>&1
    $wrapperCode = $LASTEXITCODE
    if ($wrapperCode -ne 0) { Write-Host ($wrapperOutput | Out-String) }
    Assert-True ($wrapperCode -eq 0) 'installer stays safe when the caller redirects stderr under Stop'

    # 5. Missing cargo: error before touching a running app or any installed file.
    $started2 = Start-App -ExePath $cmd.Source -WorkDir $tmp
    $proc = $started2.Proc
    Assert-True ($started2.Title -eq 'Budgeter') 'app started again for the missing-cargo check'
    $snapshot = Get-ArtifactSnapshot
    $noCargoPath = "$env:SystemRoot\System32;$env:SystemRoot"
    $noCargo = Invoke-Installer -PathOverride $noCargoPath
    Assert-True ($noCargo.Code -ne 0) 'missing cargo exits non-zero'
    Assert-True ($noCargo.Output -match 'cargo') 'missing cargo explains that cargo is needed'
    Assert-True (-not $proc.HasExited) 'missing cargo leaves the running app open'
    Assert-SnapshotUnchanged $snapshot (Get-ArtifactSnapshot) 'missing cargo leaves installed files untouched'
    Stop-App $proc

    # 6. Failed build: non-zero exit, clear message, every copy and shortcut untouched.
    $fakeBin = Join-Path $env:TEMP ('budgeter-fake-cargo-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Force -Path $fakeBin | Out-Null
    Set-Content -LiteralPath (Join-Path $fakeBin 'cargo.cmd') -Value "@echo fake cargo failure 1>&2`r`n@exit /b 3`r`n" -Encoding ASCII
    $snapshot = Get-ArtifactSnapshot
    $failed = Invoke-Installer -PathOverride "$fakeBin;$env:PATH"
    Assert-True ($failed.Code -ne 0) 'failed build exits non-zero'
    Assert-True (($failed.Output -match 'cargo') -or ($failed.Output -match 'build')) 'failed build explains the cargo/build problem'
    Assert-SnapshotUnchanged $snapshot (Get-ArtifactSnapshot) 'failed build leaves installed files untouched'
    Remove-Item -LiteralPath $fakeBin -Recurse -Force -ErrorAction SilentlyContinue

    # 7. A process named budgeter that never closes: installer gives up after its
    #    deadline with a clear message and leaves installed files untouched.
    $stubbornDir = Join-Path $tmp 'stubborn'
    New-Item -ItemType Directory -Force -Path $stubbornDir | Out-Null
    $stubbornExe = Join-Path $stubbornDir 'budgeter.exe'
    Copy-Item -LiteralPath $psExe -Destination $stubbornExe -Force
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $stubbornExe
    $psi.Arguments = '-NoProfile -Command "Start-Sleep -Seconds 30"'
    $psi.WorkingDirectory = $tmp
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.WindowStyle = [System.Diagnostics.ProcessWindowStyle]::Hidden
    $stubborn = [System.Diagnostics.Process]::Start($psi)
    Start-Sleep -Milliseconds 900
    Assert-True (-not $stubborn.HasExited) 'stubborn budgeter process is running'
    $snapshot = Get-ArtifactSnapshot
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    $refused = Invoke-Installer
    $watch.Stop()
    Assert-True ($refused.Code -ne 0) 'refusing to close exits non-zero'
    Assert-True ($refused.Output -match 'still running') 'refusing to close explains the running process'
    Assert-True ($watch.Elapsed.TotalSeconds -ge 5 -and $watch.Elapsed.TotalSeconds -lt 20) 'refusing to close waits about the 6 s deadline'
    Assert-True (-not $stubborn.HasExited) 'stubborn process was never force-killed'
    Assert-SnapshotUnchanged $snapshot (Get-ArtifactSnapshot) 'refusing to close leaves installed files untouched'
} finally {
    Stop-App $proc
    if ($stubborn -and -not $stubborn.HasExited) {
        $stubborn.Kill()
        [void]$stubborn.WaitForExit(3000)
    }
    if ($null -eq $oldData) { Remove-Item Env:BUDGETER_DATA -ErrorAction SilentlyContinue } else { $env:BUDGETER_DATA = $oldData }
    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host 'install smoke check passed'

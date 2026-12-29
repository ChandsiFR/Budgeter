#Requires -Version 5.1
# One-command local installer for Budgeter: builds the release, copies the app
# and the `budgeter` command, and creates Desktop + Start Menu shortcuts.
# No admin rights, no registry edits, no PATH edits, never touches budget data.
$ErrorActionPreference = 'Stop'

function Stop-RunningBudgeter {
    $running = @(Get-Process -Name budgeter -ErrorAction SilentlyContinue)
    if ($running.Count -eq 0) { return }
    Write-Host 'Closing the running Budgeter...'
    $deadline = (Get-Date).AddSeconds(6)
    $asked = @{}
    while ($true) {
        $alive = @()
        foreach ($proc in $running) {
            try {
                if ($proc.HasExited) { continue }
                $proc.Refresh()
            } catch {
                continue
            }
            if (-not $asked.ContainsKey($proc.Id) -and $proc.MainWindowHandle -ne [IntPtr]::Zero) {
                [void]$proc.CloseMainWindow()
                $asked[$proc.Id] = $true
            }
            $alive += $proc
        }
        if ($alive.Count -eq 0) { return }
        if ((Get-Date) -ge $deadline) {
            throw "Budgeter is still running (PID $($alive[0].Id)). Close it and run install.ps1 again."
        }
        Start-Sleep -Milliseconds 150
    }
}

function New-Shortcut {
    param(
        [string]$LinkPath,
        [string]$TargetExe,
        [string]$WorkDir
    )
    $shell = $null
    $shortcut = $null
    try {
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut($LinkPath)
        $shortcut.TargetPath = $TargetExe
        $shortcut.WorkingDirectory = $WorkDir
        $shortcut.IconLocation = "$TargetExe,0"
        $shortcut.Description = 'Budgeter - simple monthly budget'
        $shortcut.Save()
    } finally {
        if ($shortcut) { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($shortcut) }
        if ($shell) { [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($shell) }
    }
}

function Test-OnPath {
    param([string]$Folder)
    $entries = @()
    $entries += ([Environment]::GetEnvironmentVariable('Path', 'User') -split ';')
    $entries += ([Environment]::GetEnvironmentVariable('Path', 'Machine') -split ';')
    $normalized = $Folder.TrimEnd('\')
    foreach ($entry in $entries) {
        if ([string]::IsNullOrWhiteSpace($entry)) { continue }
        if ($entry.Trim().Trim('"').TrimEnd('\') -ieq $normalized) { return $true }
    }
    return $false
}

try {
    $repoRoot = $PSScriptRoot
    if ([string]::IsNullOrWhiteSpace($repoRoot)) {
        throw 'Could not locate the repository folder.'
    }

    $desktop = [Environment]::GetFolderPath('Desktop')
    if ([string]::IsNullOrWhiteSpace($desktop) -or -not (Test-Path -LiteralPath $desktop)) {
        throw 'Could not find the Desktop folder for the shortcut.'
    }
    $programs = [Environment]::GetFolderPath('Programs')
    if ([string]::IsNullOrWhiteSpace($programs) -or -not (Test-Path -LiteralPath $programs)) {
        throw 'Could not find the Start Menu Programs folder for the shortcut.'
    }

    $cargo = Get-Command cargo -ErrorAction SilentlyContinue
    if (-not $cargo) {
        throw 'cargo was not found on PATH. Install Rust or run this from a machine with the Rust toolchain.'
    }

    Stop-RunningBudgeter

    Push-Location -LiteralPath $repoRoot
    try {
        $previous = $ErrorActionPreference
        # Windows PowerShell 5.1 turns redirected native stderr into ErrorRecords
        # under Stop; route cargo's progress to normal output while it runs.
        $ErrorActionPreference = 'Continue'
        try {
            & cargo build --release --locked --bin budgeter 2>&1 | ForEach-Object { "$_" }
            $buildExit = $LASTEXITCODE
        } finally {
            $ErrorActionPreference = $previous
        }
    } finally {
        Pop-Location
    }
    if ($buildExit -ne 0) {
        throw "cargo build failed (exit code $buildExit)."
    }

    $builtExe = Join-Path $repoRoot 'target\release\budgeter.exe'
    if (-not (Test-Path -LiteralPath $builtExe)) {
        throw "The build finished but $builtExe was not created."
    }

    $distExe = Join-Path $repoRoot 'dist\Budgeter.exe'
    $installDir = Join-Path $env:LOCALAPPDATA 'Programs\Budgeter'
    $installExe = Join-Path $installDir 'Budgeter.exe'
    $cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
    $commandExe = Join-Path $cargoBin 'budgeter.exe'

    foreach ($dir in @((Split-Path -Parent $distExe), $installDir, $cargoBin)) {
        if (-not (Test-Path -LiteralPath $dir)) {
            New-Item -ItemType Directory -Force -Path $dir | Out-Null
        }
    }

    Copy-Item -LiteralPath $builtExe -Destination $distExe -Force
    Copy-Item -LiteralPath $builtExe -Destination $installExe -Force
    Copy-Item -LiteralPath $builtExe -Destination $commandExe -Force

    $desktopLink = Join-Path $desktop 'Budgeter.lnk'
    $startLink = Join-Path $programs 'Budgeter.lnk'
    New-Shortcut -LinkPath $desktopLink -TargetExe $installExe -WorkDir $installDir
    New-Shortcut -LinkPath $startLink -TargetExe $installExe -WorkDir $installDir

    if (-not (Test-OnPath -Folder $cargoBin)) {
        Write-Warning "Add $cargoBin to your PATH to use the 'budgeter' command (press Win+R and type budgeter)."
    }

    $version = (Get-Item -LiteralPath $installExe).VersionInfo.ProductVersion
    Write-Host ''
    Write-Host "Budgeter $version is installed."
    Write-Host "  App:      $installExe"
    Write-Host "  Command:  $commandExe"
    Write-Host "  Desktop:  $desktopLink"
    Write-Host "  Start:    $startLink"
    Write-Host 'Open it from the Desktop or Start Menu, or press Win+R and type budgeter.'
    exit 0
} catch {
    [Console]::Error.WriteLine('install.ps1: ' + $_.Exception.Message)
    exit 1
}

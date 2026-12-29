#Requires -Version 5.1
# One-command local installer for Budgeter: builds the desktop release and the
# phone companion server, copies both, creates Desktop, Start Menu and Startup
# shortcuts, starts the server and publishes it on the tailnet at /budgeter.
# No admin rights, no registry edits, no PATH edits, never touches budget data.
$ErrorActionPreference = 'Stop'

$ServerPort = 3917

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
                if ($proc.CloseMainWindow()) {
                    $asked[$proc.Id] = $true
                }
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

function Stop-RunningServer {
    $servers = @(Get-Process -Name 'budgeter-server' -ErrorAction SilentlyContinue)
    if ($servers.Count -eq 0) { return }
    foreach ($proc in $servers) {
        try { Stop-Process -Id $proc.Id -Force -ErrorAction Stop } catch { }
    }
    Start-Sleep -Milliseconds 300
}

function New-Shortcut {
    param(
        [string]$LinkPath,
        [string]$TargetExe,
        [string]$WorkDir,
        [string]$Description = 'Budgeter - simple monthly budget',
        [int]$WindowStyle = 1
    )
    $shell = $null
    $shortcut = $null
    try {
        $shell = New-Object -ComObject WScript.Shell
        $shortcut = $shell.CreateShortcut($LinkPath)
        $shortcut.TargetPath = $TargetExe
        $shortcut.WorkingDirectory = $WorkDir
        $shortcut.IconLocation = "$TargetExe,0"
        $shortcut.Description = $Description
        $shortcut.WindowStyle = $WindowStyle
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

function Wait-Health {
    param([int]$Port, [int]$Seconds = 5)
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        try {
            $response = Invoke-WebRequest -Uri "http://127.0.0.1:$Port/healthz" -UseBasicParsing -TimeoutSec 2
            if ($response.StatusCode -eq 200) { return $true }
        } catch { }
        Start-Sleep -Milliseconds 250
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
    $startup = [Environment]::GetFolderPath('Startup')
    if ([string]::IsNullOrWhiteSpace($startup) -or -not (Test-Path -LiteralPath $startup)) {
        throw 'Could not find the Startup folder for the phone companion server.'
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
            & cargo build --release --locked --bin budgeter --bin budgeter-server 2>&1 | ForEach-Object { "$_" }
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
    $builtServerExe = Join-Path $repoRoot 'target\release\budgeter-server.exe'
    if (-not (Test-Path -LiteralPath $builtExe)) {
        throw "The build finished but $builtExe was not created."
    }
    if (-not (Test-Path -LiteralPath $builtServerExe)) {
        throw "The build finished but $builtServerExe was not created."
    }

    Stop-RunningServer

    $distExe = Join-Path $repoRoot 'dist\Budgeter.exe'
    $installDir = Join-Path $env:LOCALAPPDATA 'Programs\Budgeter'
    $installExe = Join-Path $installDir 'Budgeter.exe'
    $serverExe = Join-Path $installDir 'budgeter-server.exe'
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
    Copy-Item -LiteralPath $builtServerExe -Destination $serverExe -Force

    $desktopLink = Join-Path $desktop 'Budgeter.lnk'
    $startLink = Join-Path $programs 'Budgeter.lnk'
    $startupLink = Join-Path $startup 'Budgeter Server.lnk'
    New-Shortcut -LinkPath $desktopLink -TargetExe $installExe -WorkDir $installDir
    New-Shortcut -LinkPath $startLink -TargetExe $installExe -WorkDir $installDir
    New-Shortcut -LinkPath $startupLink -TargetExe $serverExe -WorkDir $installDir -Description 'Budgeter phone companion server' -WindowStyle 7

    if (-not (Test-OnPath -Folder $cargoBin)) {
        Write-Warning "Add $cargoBin to your PATH to use the 'budgeter' command (press Win+R and type budgeter)."
    }

    # The installed server must always use the real default data path and port:
    # never let a caller's dev/QA overrides leak into the background process.
    $savedData = $env:BUDGETER_DATA
    $savedPort = $env:BUDGETER_PORT
    $savedLog = $env:BUDGETER_SERVER_LOG
    Remove-Item Env:BUDGETER_DATA -ErrorAction SilentlyContinue
    Remove-Item Env:BUDGETER_PORT -ErrorAction SilentlyContinue
    Remove-Item Env:BUDGETER_SERVER_LOG -ErrorAction SilentlyContinue
    try {
        Start-Process -FilePath $serverExe -WindowStyle Hidden | Out-Null
    } finally {
        if ($null -ne $savedData) { $env:BUDGETER_DATA = $savedData }
        if ($null -ne $savedPort) { $env:BUDGETER_PORT = $savedPort }
        if ($null -ne $savedLog) { $env:BUDGETER_SERVER_LOG = $savedLog }
    }
    $healthy = Wait-Health -Port $ServerPort
    if (-not $healthy) {
        Write-Warning "The companion server did not answer on http://127.0.0.1:$ServerPort/healthz. See $env:LOCALAPPDATA\Budgeter\server.log"
    }

    $phoneUrl = $null
    $tailscale = Get-Command tailscale -ErrorAction SilentlyContinue
    if ($tailscale) {
        $previous = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        try {
            & tailscale serve --bg --set-path /budgeter "http://127.0.0.1:$ServerPort" 2>&1 | ForEach-Object { "$_" } | Out-Null
            $serveExit = $LASTEXITCODE
        } finally {
            $ErrorActionPreference = $previous
        }
        if ($serveExit -ne 0) {
            Write-Warning "Tailscale Serve was not configured. Run: tailscale serve --bg --set-path /budgeter http://127.0.0.1:$ServerPort"
        } else {
            try {
                $statusText = (& tailscale status --json 2>$null | Out-String)
                $status = $statusText | ConvertFrom-Json
                $dnsName = [string]$status.Self.DNSName
                if (-not [string]::IsNullOrWhiteSpace($dnsName)) {
                    $phoneUrl = "https://$($dnsName.TrimEnd('.'))/budgeter/"
                }
            } catch { }
        }
    }

    $version = (Get-Item -LiteralPath $installExe).VersionInfo.ProductVersion
    Write-Host ''
    Write-Host "Budgeter $version is installed."
    Write-Host "  App:      $installExe"
    Write-Host "  Command:  $commandExe"
    Write-Host "  Desktop:  $desktopLink"
    Write-Host "  Start:    $startLink"
    Write-Host "  Server:   $serverExe"
    Write-Host "  Startup:  $startupLink"
    if ($phoneUrl) {
        Write-Host "  Phone:    $phoneUrl  (Tailscale only, PC on)"
    } else {
        Write-Host "  Phone:    run 'tailscale serve --bg --set-path /budgeter http://127.0.0.1:$ServerPort' then open https://<this-pc>.<tailnet>.ts.net/budgeter/"
    }
    Write-Host 'Open it from the Desktop or Start Menu, or press Win+R and type budgeter.'
    exit 0
} catch {
    [Console]::Error.WriteLine('install.ps1: ' + $_.Exception.Message)
    exit 1
}

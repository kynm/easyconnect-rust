# Stop and remove the EasyConnect Rust Windows autostart Scheduled Task.
[CmdletBinding()]
param(
    [string]$TaskName = "EasyConnectRust-AutoStart",
    [string]$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
)

$ErrorActionPreference = "Stop"

$runnerScript = Join-Path $RepoRoot "deploy\windows\run-autostart.ps1"
if (Test-Path -LiteralPath $runnerScript) {
    & $runnerScript -RepoRoot $RepoRoot -Stop
    Start-Sleep -Seconds 2
}

$task = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
if ($task) {
    Stop-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
    Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false
    Write-Output "Unregistered Scheduled Task '$TaskName'."
} else {
    Write-Output "Scheduled Task '$TaskName' was not registered."
}

Get-Process -Name "easyconnect-server" -ErrorAction SilentlyContinue | ForEach-Object {
    if ($_.Path -and $_.Path.StartsWith($RepoRoot, [System.StringComparison]::OrdinalIgnoreCase)) {
        Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
        Write-Output "Stopped easyconnect-server (PID $($_.Id))."
    }
}

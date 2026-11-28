# Register EasyConnect Rust to start automatically when the current Windows user logs on.
[CmdletBinding()]
param(
    [string]$TaskName = "EasyConnectRust-AutoStart",
    [string]$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path,
    [switch]$StartNow
)

$ErrorActionPreference = "Stop"

$runnerScript = Join-Path $RepoRoot "deploy\windows\run-autostart.ps1"
$binaryPath = Join-Path $RepoRoot "target\release\easyconnect-server.exe"

if (-not (Test-Path -LiteralPath $runnerScript)) {
    throw "Runner script not found: $runnerScript"
}
if (-not (Test-Path -LiteralPath $binaryPath)) {
    throw "Release binary not found: $binaryPath. Run 'cargo build --workspace --release --locked' first."
}

$powershellExe = Join-Path $env:SystemRoot "System32\WindowsPowerShell\v1.0\powershell.exe"
$arguments = "-NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$runnerScript`" -RepoRoot `"$RepoRoot`""

$action = New-ScheduledTaskAction `
    -Execute $powershellExe `
    -Argument $arguments `
    -WorkingDirectory $RepoRoot

$trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
$trigger.Delay = "PT10S"

$principal = New-ScheduledTaskPrincipal `
    -UserId $env:USERNAME `
    -LogonType Interactive `
    -RunLevel Limited

$settings = New-ScheduledTaskSettingsSet `
    -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries `
    -ExecutionTimeLimit ([TimeSpan]::Zero) `
    -MultipleInstances IgnoreNew `
    -RestartCount 3 `
    -RestartInterval (New-TimeSpan -Minutes 1) `
    -StartWhenAvailable

Register-ScheduledTask `
    -TaskName $TaskName `
    -Action $action `
    -Trigger $trigger `
    -Principal $principal `
    -Settings $settings `
    -Description "Auto-start EasyConnect Rust server (127.0.0.1:8091) when Windows starts" `
    -Force | Out-Null

Write-Output "Registered Scheduled Task '$TaskName' for user '$env:USERNAME'."

if ($StartNow) {
    Start-ScheduledTask -TaskName $TaskName
    Write-Output "Started Scheduled Task '$TaskName'."
}

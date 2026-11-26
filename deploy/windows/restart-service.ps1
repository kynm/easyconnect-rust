param([string]$ServiceName = "EasyConnectRust")
$ErrorActionPreference = "Stop"
Restart-Service -Name $ServiceName -Force
Start-Sleep -Seconds 2
& (Join-Path $PSScriptRoot "health-check.ps1")

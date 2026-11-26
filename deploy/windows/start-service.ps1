param([string]$ServiceName = "EasyConnectRust")
$ErrorActionPreference = "Stop"
Start-Service -Name $ServiceName
Start-Sleep -Seconds 2
& (Join-Path $PSScriptRoot "health-check.ps1")

param([string]$ServiceName = "EasyConnectRust")
$ErrorActionPreference = "Stop"
Stop-Service -Name $ServiceName -Force
Write-Output "Stopped service $ServiceName"

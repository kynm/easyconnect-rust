param(
    [Parameter(Mandatory = $true)]
    [string]$SourceBinary,
    [string]$ServiceRoot = "D:\services\easyconnect",
    [string]$ServiceName = "EasyConnectRust"
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $SourceBinary)) {
    Write-Error "Release binary not found: $SourceBinary"
    exit 1
}

$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$releaseDir = Join-Path $ServiceRoot "releases\$stamp"
New-Item -ItemType Directory -Force -Path $releaseDir | Out-Null
Copy-Item -Path $SourceBinary -Destination (Join-Path $releaseDir "easyconnect-server.exe") -Force

$currentLink = Join-Path $ServiceRoot "current"
Stop-Service -Name $ServiceName -ErrorAction SilentlyContinue
if (Test-Path $currentLink) {
    Remove-Item -Path $currentLink -Force
}
New-Item -ItemType Junction -Path $currentLink -Target $releaseDir | Out-Null

Start-Service -Name $ServiceName
Start-Sleep -Seconds 3
& (Join-Path $PSScriptRoot "health-check.ps1")
Write-Output "Deployed release $stamp successfully."

param(
    [Parameter(Mandatory = $true)]
    [string]$TargetReleaseDir,
    [string]$ServiceRoot = "D:\services\easyconnect",
    [string]$ServiceName = "EasyConnectRust"
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $TargetReleaseDir)) {
    Write-Error "Target release directory does not exist: $TargetReleaseDir"
    exit 1
}

$currentLink = Join-Path $ServiceRoot "current"
Write-Output "Stopping service $ServiceName..."
Stop-Service -Name $ServiceName -ErrorAction SilentlyContinue

if (Test-Path $currentLink) {
    Remove-Item -Path $currentLink -Force
}
New-Item -ItemType Junction -Path $currentLink -Target $TargetReleaseDir | Out-Null

Write-Output "Starting service $ServiceName..."
Start-Service -Name $ServiceName
Start-Sleep -Seconds 3

& (Join-Path $PSScriptRoot "health-check.ps1")
Write-Output "Rollback complete -> $TargetReleaseDir"

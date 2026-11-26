param(
    [string]$ServiceRoot = "D:\services\easyconnect",
    [string]$ServiceName = "EasyConnectRust"
)
$ErrorActionPreference = "Stop"
$winsw = Join-Path $ServiceRoot "scripts\winsw.exe"
$xmlPath = Join-Path $ServiceRoot "scripts\$ServiceName.xml"
Stop-Service -Name $ServiceName -ErrorAction SilentlyContinue
& $winsw uninstall $xmlPath
Write-Output "Uninstalled service $ServiceName"

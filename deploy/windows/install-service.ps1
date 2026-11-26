param(
    [string]$ServiceRoot = "D:\services\easyconnect",
    [string]$ServiceName = "EasyConnectRust"
)

$ErrorActionPreference = "Stop"

$binary = Join-Path $ServiceRoot "current\easyconnect-server.exe"
$winsw = Join-Path $ServiceRoot "scripts\winsw.exe"
$xmlPath = Join-Path $ServiceRoot "scripts\$ServiceName.xml"

if (-not (Test-Path $binary)) {
    Write-Error "Release binary not found at $binary. Deploy a release first."
    exit 1
}
if (-not (Test-Path $winsw)) {
    Write-Error "WinSW executable not found at $winsw."
    exit 1
}

$xml = @"
<service>
  <id>$ServiceName</id>
  <name>EasyConnect Rust Server</name>
  <description>EasyConnect independent Rust backend service (loopback 127.0.0.1:8091)</description>
  <executable>$binary</executable>
  <workingdirectory>$ServiceRoot\shared\config</workingdirectory>
  <logpath>$ServiceRoot\shared\logs</logpath>
  <log mode="roll-by-size">
    <sizeThreshold>10240</sizeThreshold>
    <keepFiles>14</keepFiles>
  </log>
  <onfailure action="restart" delay="5 sec" />
  <stoptimeout>15 sec</stoptimeout>
</service>
"@

Set-Content -Path $xmlPath -Value $xml -Encoding UTF8
& $winsw install $xmlPath
Write-Output "Installed Windows Service $ServiceName (config: $xmlPath)"

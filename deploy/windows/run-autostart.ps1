# Supervised EasyConnect Rust autostart runtime for Windows Task Scheduler.
[CmdletBinding()]
param(
    [string]$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path,
    [string]$BinaryPath = "",
    [int]$MysqlPort = 3306,
    [int]$RestartDelaySeconds = 5,
    [switch]$Stop
)

$ErrorActionPreference = "Stop"

$runtimeDir = Join-Path $RepoRoot "storage\runtime"
$logsDir = Join-Path $RepoRoot "storage\logs"
$stopFile = Join-Path $runtimeDir "autostart.stop"
$lockFile = Join-Path $runtimeDir "autostart.lock"

New-Item -ItemType Directory -Path $runtimeDir, $logsDir -Force | Out-Null

if ($Stop) {
    Set-Content -LiteralPath $stopFile -Value "stop" -Encoding ASCII
    Write-Output "Stop requested via $stopFile; supervisor will stop within $RestartDelaySeconds seconds."
    return
}

if ([string]::IsNullOrWhiteSpace($BinaryPath)) {
    $BinaryPath = Join-Path $RepoRoot "target\release\easyconnect-server.exe"
}

if (-not (Test-Path -LiteralPath $BinaryPath)) {
    throw "EasyConnect Rust binary not found: $BinaryPath. Build it with 'cargo build --workspace --release --locked'."
}

$envFile = Join-Path $RepoRoot ".env"
if (-not (Test-Path -LiteralPath $envFile)) {
    throw "Missing .env file at $envFile"
}

function Test-TcpPortOpen {
    param([string]$HostName, [int]$Port)
    $client = $null
    try {
        $client = New-Object System.Net.Sockets.TcpClient
        $async = $client.BeginConnect($HostName, $Port, $null, $null)
        if (-not $async.AsyncWaitHandle.WaitOne(1500, $false)) {
            return $false
        }
        $client.EndConnect($async)
        return $true
    } catch {
        return $false
    } finally {
        if ($client) { $client.Dispose() }
    }
}

function Ensure-LocalMysqlReady {
    param([ref]$LaragonTriggered)

    if (Test-TcpPortOpen -HostName "127.0.0.1" -Port $MysqlPort) {
        return $true
    }

    if (Get-Process -Name "mysqld" -ErrorAction SilentlyContinue) {
        return $false
    }

    if (-not $LaragonTriggered.Value) {
        $laragonExe = "D:\laragon\laragon.exe"
        if ((Test-Path -LiteralPath $laragonExe) -and -not (Get-Process -Name "laragon" -ErrorAction SilentlyContinue)) {
            try {
                Start-Process -FilePath $laragonExe -WorkingDirectory "D:\laragon" | Out-Null
                $LaragonTriggered.Value = $true
            } catch {
                # Keep waiting for MySQL to start via service or manual start.
            }
        }
    }

    return $false
}

function Rotate-LogIfLarge {
    param([string]$Path, [long]$MaxBytes = 10485760)
    if (Test-Path -LiteralPath $Path) {
        $item = Get-Item -LiteralPath $Path -ErrorAction SilentlyContinue
        if ($item -and $item.Length -gt $MaxBytes) {
            $backup = "$Path.1"
            Move-Item -LiteralPath $Path -Destination $backup -Force -ErrorAction SilentlyContinue
        }
    }
}

$lock = $null
try {
    $lock = [System.IO.File]::Open($lockFile, [System.IO.FileMode]::OpenOrCreate, [System.IO.FileAccess]::ReadWrite, [System.IO.FileShare]::None)
} catch {
    Write-Output "EasyConnect Rust autostart supervisor is already running."
    return
}

Remove-Item -LiteralPath $stopFile -Force -ErrorAction SilentlyContinue

$serverProc = $null
$laragonTriggered = $false
$outLog = Join-Path $logsDir "server-out.log"
$errLog = Join-Path $logsDir "server-err.log"

try {
    Set-Location -LiteralPath $RepoRoot
    while (-not (Test-Path -LiteralPath $stopFile)) {
        if (-not $serverProc -or $serverProc.HasExited) {
            if (Ensure-LocalMysqlReady ([ref]$laragonTriggered)) {
                Rotate-LogIfLarge -Path $outLog
                Rotate-LogIfLarge -Path $errLog

                $serverProc = Start-Process `
                    -FilePath $BinaryPath `
                    -WorkingDirectory $RepoRoot `
                    -PassThru `
                    -WindowStyle Hidden `
                    -RedirectStandardOutput $outLog `
                    -RedirectStandardError $errLog
            }
        }
        Start-Sleep -Seconds $RestartDelaySeconds
    }
} finally {
    if ($serverProc -and -not $serverProc.HasExited) {
        Stop-Process -Id $serverProc.Id -Force -ErrorAction SilentlyContinue
    }
    if ($lock) {
        $lock.Dispose()
    }
}

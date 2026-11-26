param(
    [string]$BaseUrl = "http://127.0.0.1:8091",
    [int]$TimeoutSeconds = 5
)

$ErrorActionPreference = "Stop"

try {
    $live = Invoke-RestMethod -Uri "$BaseUrl/health/live" -TimeoutSec $TimeoutSeconds
    $ready = Invoke-RestMethod -Uri "$BaseUrl/health/ready" -TimeoutSec $TimeoutSeconds
    if ($live.status -eq "ok" -and $ready.status -eq "ready") {
        Write-Output "OK: EasyConnect Rust is live and ready at $BaseUrl"
        exit 0
    }
    Write-Error "UNHEALTHY: live=$($live.status) ready=$($ready.status)"
    exit 1
} catch {
    Write-Error "FAILED: Unable to reach $BaseUrl - $_"
    exit 1
}

param(
    [string]$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path,
    [string]$ServiceRoot = "D:\services\easyconnect-rust-staging",
    [string]$ServiceName = "EasyConnectRustStaging",
    [string]$HealthUrl = "http://127.0.0.1:8091",
    [switch]$SkipTests,
    [switch]$DeployWorker
)

$ErrorActionPreference = "Stop"

function Invoke-Checked {
    param(
        [string]$Label,
        [scriptblock]$Command
    )
    Write-Output "==> $Label"
    & $Command
    if ($LASTEXITCODE -ne 0) {
        throw "$Label failed with exit code $LASTEXITCODE"
    }
}

Push-Location $RepoRoot
try {
    $commit = (git rev-parse --short HEAD).Trim()
    $branch = (git rev-parse --abbrev-ref HEAD).Trim()
    Write-Output "Deploying EasyConnect Rust Staging from $branch @ $commit"

    if (-not $SkipTests) {
        Invoke-Checked "Rust fmt check" { cargo fmt --all -- --check }
        Invoke-Checked "Rust clippy check" { cargo clippy --workspace --all-targets --locked -- -D warnings }
        Invoke-Checked "Rust workspace tests" { cargo test --workspace --locked }
        Push-Location (Join-Path $RepoRoot "frontend")
        try {
            Invoke-Checked "Frontend typecheck" { npm run typecheck }
            Invoke-Checked "Frontend unit tests" { npm run test }
        } finally {
            Pop-Location
        }
    }

    Push-Location (Join-Path $RepoRoot "frontend")
    try {
        Invoke-Checked "Frontend production build" { npm run build }
    } finally {
        Pop-Location
    }

    Invoke-Checked "Rust release build" { cargo build --workspace --release --locked }

    $stamp = Get-Date -Format "yyyyMMdd-HHmmss"
    $releaseDir = Join-Path $ServiceRoot "releases\$stamp-$commit"
    $sharedConfigDir = Join-Path $ServiceRoot "shared\config"
    $sharedLogsDir = Join-Path $ServiceRoot "shared\logs"
    $sharedStorageDir = Join-Path $ServiceRoot "shared\storage"
    $backupDir = Join-Path $ServiceRoot "backups"

    New-Item -ItemType Directory -Force -Path $releaseDir, $sharedConfigDir, $sharedLogsDir, $sharedStorageDir, $backupDir | Out-Null

    $envFile = Join-Path $sharedConfigDir ".env"
    if (Test-Path $envFile) {
        $envBackup = Join-Path $backupDir "env-$stamp.bak"
        Copy-Item -Path $envFile -Destination $envBackup -Force
        Write-Output "Backed up .env to $envBackup"
    }

    $sourceExe = Join-Path $RepoRoot "target\release\easyconnect-server.exe"
    $sourceDist = Join-Path $RepoRoot "frontend\dist"
    Copy-Item -Path $sourceExe -Destination (Join-Path $releaseDir "easyconnect-server.exe") -Force
    Copy-Item -Path $sourceDist -Destination (Join-Path $releaseDir "frontend\dist") -Recurse -Force

    $currentLink = Join-Path $ServiceRoot "current"
    $svc = Get-Service -Name $ServiceName -ErrorAction SilentlyContinue
    if ($svc) {
        Write-Output "Stopping Windows Service $ServiceName..."
        Stop-Service -Name $ServiceName -Force -ErrorAction SilentlyContinue
    }

    if (Test-Path $currentLink) {
        Remove-Item -Path $currentLink -Force
    }
    New-Item -ItemType Junction -Path $currentLink -Target $releaseDir | Out-Null
    Write-Output "Updated current junction -> $releaseDir"

    if ($svc) {
        Write-Output "Starting Windows Service $ServiceName..."
        Start-Service -Name $ServiceName
        Start-Sleep -Seconds 3
        & (Join-Path $PSScriptRoot "health-check.ps1") -BaseUrl $HealthUrl
    } else {
        Write-Warning "Windows Service '$ServiceName' is not installed yet. Release staged at $releaseDir."
    }

    if ($DeployWorker) {
        $wranglerConfig = Join-Path $RepoRoot "deploy\cloudflare\wrangler.staging.jsonc"
        Invoke-Checked "Deploy Cloudflare Worker (staging)" { wrangler deploy --config $wranglerConfig }
    }

    Write-Output "Staging release $stamp-$commit completed."
} finally {
    Pop-Location
}

param(
    [string]$Database = "easyconnect",
    [string]$BackupDir = "D:\services\easyconnect\backups",
    [string]$MysqlDumpExe = "D:\laragon\bin\mysql\mysql-8.0.46-winx64\bin\mysqldump.exe",
    [string]$DbHost = "127.0.0.1",
    [int]$DbPort = 3306,
    [string]$DbUser = "root"
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $BackupDir)) { New-Item -ItemType Directory -Force -Path $BackupDir | Out-Null }

$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$outFile = Join-Path $BackupDir "$Database-$stamp.sql"

& $MysqlDumpExe -h $DbHost -P $DbPort -u $DbUser --single-transaction --routines --triggers --default-character-set=utf8mb4 --result-file=$outFile $Database
if ($LASTEXITCODE -ne 0) {
    Write-Error "mysqldump failed with exit code $LASTEXITCODE"
    exit $LASTEXITCODE
}

$hash = (Get-FileHash -Path $outFile -Algorithm SHA256).Hash
Set-Content -Path "$outFile.sha256" -Value "$hash  $(Split-Path $outFile -Leaf)" -Encoding ASCII
Write-Output "Backup created: $outFile (SHA256: $hash)"

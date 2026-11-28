# GitHub Releases için tek tıkla dağıtım paketi oluşturur: dist\GTA6-TR-Yama.zip
param(
    [string]$OutName = "GTA6-TR-Yama.zip"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

Write-Host "[1/3] Release winmm.dll derleniyor..."
cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$stage = Join-Path $root "dist\stage"
$zipPath = Join-Path $root ("dist\" + $OutName)
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
New-Item -ItemType Directory -Path (Join-Path $stage "tr_yama") | Out-Null

Write-Host "[2/3] Dosyalar paketleniyor..."
Copy-Item (Join-Path $root "target\release\winmm.dll") (Join-Path $stage "winmm.dll")
Get-ChildItem (Join-Path $root "tr_yama") -File | Where-Object {
    $_.Name -notin @("dump_en.tsv", "tr_yama.log")
} | ForEach-Object {
    Copy-Item $_.FullName (Join-Path $stage ("tr_yama\" + $_.Name))
}

Write-Host "[3/3] ZIP oluşturuluyor: $zipPath"
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zipPath -Force
Remove-Item -Recurse -Force $stage
Write-Host "Hazır! -> $zipPath"

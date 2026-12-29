# GitHub Releases için tek tıkla dağıtım paketi oluşturur: dist\GTA6-TR-Yama.zip
param(
    [string]$OutName = "GTA6-TR-Yama.zip"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

Write-Host "[1/3] Release winmm.dll derleniyor..."
# crt-static: DLL, Visual C++ paketi (VCRUNTIME140.dll) kurulu olmayan bilgisayarda da yüklensin.
cargo rustc --release --lib -- -C target-feature=+crt-static
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$dllText = [System.Text.Encoding]::ASCII.GetString([System.IO.File]::ReadAllBytes((Join-Path $root "target\release\winmm.dll")))
if ($dllText -match "VCRUNTIME140") { throw "winmm.dll, VCRUNTIME140.dll dosyasına bağımlı kalmış" }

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
# Compress-Archive, Windows PowerShell 5.1'de yolları "\" ile yazar; Linux'ta tr_yama klasörü açılmaz. Bu yüzden "/" ile yazılır.
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::Open($zipPath, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    Get-ChildItem $stage -File -Recurse | Sort-Object FullName | ForEach-Object {
        $entryName = $_.FullName.Substring($stage.Length + 1).Replace("\", "/")
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $zip, $_.FullName, $entryName, [System.IO.Compression.CompressionLevel]::Optimal
        ) | Out-Null
    }
}
finally {
    $zip.Dispose()
}
Remove-Item -Recurse -Force $stage
Write-Host "Hazır! -> $zipPath"

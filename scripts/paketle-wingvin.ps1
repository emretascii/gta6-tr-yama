# WingVIn (PengVIn'in Windows portu) için dağıtım paketi oluşturur: dist\GTA6-TR-Yama-WingVIn-Windows.zip
# pengvin\src\lib.rs değişmeden Windows için derlenir; WingVIn aynı mod arayüzünü .dll olarak yükler.
param(
    [string]$OutName = "GTA6-TR-Yama-WingVIn-Windows.zip"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

Write-Host "[1/3] tr_yama.dll derleniyor..."
$targetDir = Join-Path $root "pengvin\target"
# crt-static: DLL, Visual C++ paketi (VCRUNTIME140.dll) kurulu olmayan bilgisayarda da yüklensin.
cargo rustc --release --lib --manifest-path (Join-Path $root "pengvin\Cargo.toml") --target-dir $targetDir -- -C target-feature=+crt-static
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$dll = Join-Path $targetDir "release\tr_yama.dll"
if (-not (Test-Path $dll)) { throw "DLL bulunamadı: $dll" }

# WingVIn, bu giriş noktasını dışa açmayan DLL'leri mod saymaz.
$dllText = [System.Text.Encoding]::ASCII.GetString([System.IO.File]::ReadAllBytes($dll))
if (-not $dllText.Contains("pengvin_mod_entry")) { throw "pengvin_mod_entry DLL içinde yok: $dll" }
if ($dllText -match "VCRUNTIME140") { throw "DLL, VCRUNTIME140.dll dosyasına bağımlı kalmış: $dll" }

Write-Host "[2/3] Dosyalar toplanıyor..."
$files = @(
    @{ Name = "mod.toml"; Path = (Join-Path $root "pengvin\mod-windows.toml") },
    @{ Name = "tr_yama.dll"; Path = $dll }
)
Get-ChildItem (Join-Path $root "tr_yama") -File | Where-Object {
    ($_.Name -eq "tr_yama.ini" -or $_.Extension -ieq ".tsv") -and
    $_.Name -notin @("dump_en.tsv", "ornek.tsv")
} | Sort-Object Name | ForEach-Object {
    $files += @{ Name = $_.Name; Path = $_.FullName }
}

$distDir = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $distDir | Out-Null
$zipPath = Join-Path $distDir $OutName
if (Test-Path $zipPath) { Remove-Item -Force $zipPath }

Write-Host "[3/3] ZIP oluşturuluyor: $zipPath"
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::Open($zipPath, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($f in $files) {
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $zip, $f.Path, ("tr_yama/" + $f.Name), [System.IO.Compression.CompressionLevel]::Optimal
        ) | Out-Null
    }
}
finally {
    $zip.Dispose()
}
Write-Host "Hazır! -> $zipPath"

# PengVIn (yerel Linux portu) için dağıtım paketi oluşturur: dist\GTA6-TR-Yama-PengVIn-Linux.zip
param(
    [string]$OutName = "GTA6-TR-Yama-PengVIn-Linux.zip",
    [string]$Distro = "Ubuntu-24.04"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Convert-ToWslPath {
    param([Parameter(Mandatory = $true)][string]$WinPath)
    $converted = & wsl -d $Distro -e wslpath -a -u $WinPath
    if ($LASTEXITCODE -ne 0) {
        throw "wslpath başarısız (çıkış=$LASTEXITCODE): $WinPath"
    }
    return (($converted | Select-Object -Last 1) -as [string]).Trim()
}

# Uzun Windows yollarına (260+) karşı cargo target ve ara çıktıları kısa geçici klasörde tut.
$workTmp = Join-Path ([System.IO.Path]::GetTempPath()) "gta6-tr-yama-pengvin-build"
$targetDir = Join-Path $workTmp "target"
$outSo = Join-Path $workTmp "libtr_yama.so"
$mapFile = Join-Path $workTmp "exports.map"
$stage = Join-Path $workTmp "stage"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
if (Test-Path $outSo) { Remove-Item -Force $outSo }
New-Item -ItemType Directory -Force -Path $workTmp | Out-Null

Write-Host "[1/4] Linux staticlib (libtr_yama.a) derleniyor..."
cargo rustc --release `
    --manifest-path (Join-Path $root "pengvin\Cargo.toml") `
    --lib `
    --crate-type staticlib `
    --target x86_64-unknown-linux-gnu `
    --target-dir $targetDir
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$staticLib = Join-Path $targetDir "x86_64-unknown-linux-gnu\release\libtr_yama.a"
if (-not (Test-Path $staticLib)) {
    throw "Staticlib bulunamadı: $staticLib"
}

# Yalnızca pengvin_mod_entry dışa açılsın (LF satır sonu ile).
$versionScript = "{`n  global:`n    pengvin_mod_entry;`n  local:`n    *;`n};`n"
[System.IO.File]::WriteAllText($mapFile, $versionScript, (New-Object System.Text.UTF8Encoding($false)))

Write-Host "[2/4] WSL ($Distro) gcc ile libtr_yama.so bağlanıyor..."
$wslA = Convert-ToWslPath $staticLib
$wslMap = Convert-ToWslPath $mapFile
$wslSo = Convert-ToWslPath $outSo

& wsl -d $Distro -e gcc -shared -o $wslSo `
    "-Wl,-u,pengvin_mod_entry" `
    "-Wl,--version-script=$wslMap" `
    "-Wl,--gc-sections" `
    "-Wl,-z,defs" `
    "-Wl,-z,now" `
    "-Wl,-z,relro" `
    "-s" `
    $wslA `
    "-lgcc_s" "-lpthread" "-ldl" "-lm" "-lc"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
if (-not (Test-Path $outSo)) {
    throw "libtr_yama.so üretilemedi: $outSo"
}

Write-Host "[3/4] Semboller ve GLIBC sürümü denetleniyor (<= GLIBC_2.34)..."
$symLines = & wsl -d $Distro -e objdump -T $wslSo
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

if (-not ($symLines -match '\bpengvin_mod_entry\b')) {
    throw "pengvin_mod_entry dışa aktarılan semboller arasında yok!"
}

$maxMajor = 0
$maxMinor = 0
$maxPatch = 0
$maxLabel = "none"
$tooNew = @()

foreach ($line in $symLines) {
    foreach ($m in [regex]::Matches($line, 'GLIBC_(\d+)\.(\d+)(?:\.(\d+))?')) {
        $maj = [int]$m.Groups[1].Value
        $min = [int]$m.Groups[2].Value
        $pat = if ($m.Groups[3].Success) { [int]$m.Groups[3].Value } else { 0 }
        if (
            $maj -gt $maxMajor -or
            ($maj -eq $maxMajor -and $min -gt $maxMinor) -or
            ($maj -eq $maxMajor -and $min -eq $maxMinor -and $pat -gt $maxPatch)
        ) {
            $maxMajor = $maj
            $maxMinor = $min
            $maxPatch = $pat
            $maxLabel = $m.Value
        }
        if ($maj -gt 2 -or ($maj -eq 2 -and $min -gt 34) -or ($maj -eq 2 -and $min -eq 34 -and $pat -gt 0)) {
            $tooNew += "$($m.Value): $line"
        }
    }
}

Write-Host "En yüksek GLIBC gereksinimi: $maxLabel"
if ($tooNew.Count -gt 0) {
    $tooNew | ForEach-Object { Write-Error $_ }
    throw "GLIBC_2.34 sınırı aşıldı (en yüksek: $maxLabel)"
}

Write-Host "[4/4] ZIP paketleniyor (Unix '/' ayraçlı)..."
$distDir = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $distDir | Out-Null
$zipPath = Join-Path $distDir $OutName
if (Test-Path $zipPath) { Remove-Item -Force $zipPath }

$stageMod = Join-Path $stage "tr_yama"
New-Item -ItemType Directory -Force -Path $stageMod | Out-Null
Copy-Item (Join-Path $root "pengvin\mod.toml") (Join-Path $stageMod "mod.toml")
Copy-Item $outSo (Join-Path $stageMod "libtr_yama.so")

Get-ChildItem (Join-Path $root "tr_yama") -File | Where-Object {
    ($_.Name -eq "tr_yama.ini" -or $_.Extension -ieq ".tsv") -and
    $_.Name -notin @("dump_en.tsv", "ornek.tsv", "tr_yama.log")
} | ForEach-Object {
    Copy-Item $_.FullName (Join-Path $stageMod $_.Name)
}

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::Open($zipPath, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    Get-ChildItem $stageMod -File | Sort-Object Name | ForEach-Object {
        $entryName = "tr_yama/" + $_.Name
        [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
            $zip,
            $_.FullName,
            $entryName,
            [System.IO.Compression.CompressionLevel]::Optimal
        ) | Out-Null
    }
}
finally {
    $zip.Dispose()
}

Remove-Item -Recurse -Force $stage
Write-Host "Hazır! -> $zipPath"

param(
    [string]$Version = "",
    [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $Version) {
    $match = Select-String -Path (Join-Path $root "Cargo.toml") -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
    if (-not $match) { throw "Could not read version from Cargo.toml" }
    $Version = $match.Matches[0].Groups[1].Value
}

$dist = Join-Path $root "dist"
if (Test-Path $dist) { Remove-Item $dist -Recurse -Force }
New-Item -ItemType Directory -Path $dist | Out-Null

if (-not $SkipBuild) {
    Write-Host "Building ByteOn-RS $Version (release)..."
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
}

$exe = Join-Path $root "target\release\byteon-rs.exe"
if (-not (Test-Path $exe)) { throw "Missing release binary: $exe" }

$portableName = "ByteOn-RS-$Version-win64-portable"
$portableDir = Join-Path $dist $portableName
New-Item -ItemType Directory -Path $portableDir -Force | Out-Null
Copy-Item $exe $portableDir
foreach ($file in @("README.md", "LICENSE", "THIRD_PARTY_NOTICES.md")) {
    Copy-Item (Join-Path $root $file) $portableDir
}

$portableZip = Join-Path $dist "$portableName.zip"
Compress-Archive -Path (Join-Path $portableDir "*") -DestinationPath $portableZip -CompressionLevel Optimal
if (-not (Test-Path $portableZip)) { throw "Portable zip was not created" }

$payloadDir = Join-Path $dist "payload"
New-Item -ItemType Directory -Path $payloadDir -Force | Out-Null
Get-ChildItem $portableDir | Copy-Item -Destination $payloadDir
$payloadZip = Join-Path $dist "payload.zip"
Compress-Archive -Path (Join-Path $payloadDir "*") -DestinationPath $payloadZip -CompressionLevel Optimal

$env:BYTEON_SETUP_PAYLOAD = $payloadZip
$env:BYTEON_VERSION = $Version
$installerManifest = Join-Path $root "installer\Cargo.toml"
Write-Host "Building installer $Version (release)..."
cargo build --release --manifest-path $installerManifest --locked
if ($LASTEXITCODE -ne 0) { throw "installer build failed" }

$setup = Join-Path $dist "ByteOn-RS-$Version-win64-setup.exe"
Copy-Item (Join-Path $root "installer\target\release\byteon-rs-setup.exe") $setup

$assetNames = @(
    "$portableName.zip",
    "ByteOn-RS-$Version-win64-setup.exe"
)
$lines = foreach ($name in $assetNames) {
    $hash = (Get-FileHash -Algorithm SHA256 (Join-Path $dist $name)).Hash.ToLowerInvariant()
    "$hash  $name"
}
$utf8 = New-Object System.Text.UTF8Encoding($false)
$sumText = ($lines -join "`n") + "`n"
[System.IO.File]::WriteAllText((Join-Path $dist "SHA256SUMS.txt"), $sumText, $utf8)

Remove-Item $portableDir -Recurse -Force
Remove-Item $payloadDir -Recurse -Force
Remove-Item $payloadZip -Force
Remove-Item Env:\BYTEON_SETUP_PAYLOAD
Remove-Item Env:\BYTEON_VERSION

Write-Host ""
Write-Host "Release artifacts in $dist :"
Get-ChildItem $dist -File | ForEach-Object {
    "{0}  {1:N1} MB" -f $_.Name, ($_.Length / 1MB)
}

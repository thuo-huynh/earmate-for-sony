# Builds an unsigned MSIX for Store submission (the Store signs it).
# Needs: Rust (x86_64-pc-windows-msvc), Node.js and the Windows SDK (makeappx.exe on PATH).
# For local testing, sign the package with a self-signed certificate (see README).
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    Push-Location "crates\app\ui"
    try {
        npm ci
        npm run build
    } finally {
        Pop-Location
    }
    cargo build --release -p earmate --features custom-protocol
    $layout = Join-Path $root "target\msix"
    Remove-Item -Recurse -Force $layout -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force "$layout\Images" | Out-Null
    Copy-Item "target\release\earmate.exe" $layout
    Copy-Item "packaging\AppxManifest.xml" $layout
    Copy-Item "packaging\Images\*" "$layout\Images"
    Copy-Item "LICENSE" $layout
    makeappx pack /o /d $layout /p "target\EarmateForSony.msix"
    Write-Host "Built target\EarmateForSony.msix"
} finally {
    Pop-Location
}

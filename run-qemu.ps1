$ErrorActionPreference = "Stop"

$buildDir = "target\x86_64-unknown-none\debug"
$kernel = "$buildDir\lunar-kernel"

if (-not (Test-Path $kernel)) {
    Write-Host "Building kernel for x86_64-unknown-none..."
    cargo build --target x86_64-unknown-none
}

$qemuPath = Get-Command qemu-system-x86_64 -ErrorAction SilentlyContinue
if (-not $qemuPath) {
    $qemuDir = "C:\Program Files\qemu"
    if (Test-Path (Join-Path $qemuDir "qemu-system-x86_64.exe")) {
        $env:PATH += ";$qemuDir"
        $qemuPath = Get-Command qemu-system-x86_64 -ErrorAction SilentlyContinue
    }
}

if (-not $qemuPath) {
    Write-Host "ERROR: qemu-system-x86_64 not found in PATH."
    Write-Host "Install QEMU: choco install qemu"
    Write-Host "Or download from: https://qemu.weilnetz.de/w64/"
    exit 1
}

$espImg = Join-Path $PSScriptRoot "esp.img"
if (-not (Test-Path $espImg)) {
    Write-Host "Creating ESP disk image..."
    fsutil file createnew $espImg 1048576
}

Write-Host "Starting LunarOS in QEMU..."
Write-Host "Kernel: $kernel"
Write-Host "ESP: $espImg"

qemu-system-x86_64 `
    -display sdl `
    -m 512M `
    -kernel $kernel `
    -serial stdio `
    -drive format=raw,file=$espImg
$ErrorActionPreference = "Stop"

$buildDir = "target\x86_64-unknown-none\debug"
$kernel = "$buildDir\lunar-kernel"

Write-Host "Building kernel for x86_64-unknown-none..."
cargo build --target x86_64-unknown-none
Write-Host "Injecting PVH ELF note..."
python3 inject_pvh_note.py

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

$espImg = "esp.img"
if (-not (Test-Path $espImg)) {
    Write-Host "Creating ESP disk image..."
    fsutil file createnew $espImg 1048576
}

Write-Host "Starting LunarOS in QEMU..."
Write-Host "Kernel: $kernel"
Write-Host "ESP: $espImg"
Write-Host "Serial log: serial.log"

qemu-system-x86_64 `
    -display none `
    -no-reboot `
    -m 512M `
    -kernel $kernel `
    -serial file:serial.log `
    -drive format=raw,file=$espImg
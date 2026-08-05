$ErrorActionPreference = "Stop"

$buildDir = "target\x86_64-unknown-none\debug"
$kernel = "$buildDir\lunar-kernel"

$needsBuild = $true
if (Test-Path $kernel) {
    $lastBuild = (Get-Item $kernel).LastWriteTime
    $lastSrc = (Get-ChildItem "crates\lunar-kernel\src" -Recurse -File | Sort-Object LastWriteTime -Descending | Select-Object -First 1).LastWriteTime
    if ($lastSrc -le $lastBuild) {
        $needsBuild = $false
    }
}

if ($needsBuild) {
    Write-Host "Building kernel for x86_64-unknown-none..."
    cargo build --target x86_64-unknown-none
    Write-Host "Injecting PVH ELF note..."
    python3 inject_pvh_note.py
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

$espImg = "esp.img"
if (-not (Test-Path $espImg)) {
    Write-Host "Creating ESP disk image..."
    fsutil file createnew $espImg 1048576
}

Write-Host "Starting LunarOS in QEMU..."
Write-Host "Kernel: $kernel"
Write-Host "ESP: $espImg"

qemu-system-x86_64 `
    -display none `
    -m 512M `
    -kernel $kernel `
    -serial stdio `
    -drive format=raw,file=$espImg
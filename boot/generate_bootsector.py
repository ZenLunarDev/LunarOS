#!/usr/bin/env python3
import struct
import sys

def generate_bootsector(stub_sectors: int) -> bytes:
    boot = bytearray(512)

    # =========================================================
    # 16-bit real-mode boot sector
    # =========================================================

    # cli
    boot[0] = 0xFA

    # xor %ax, %ax
    boot[1:3] = b"\x31\xC0"

    # mov %ax, %ds
    boot[3:5] = b"\x8E\xD8"

    # mov %ax, %es
    boot[5:7] = b"\x8E\xC0"

    # mov %ax, %ss
    boot[7:9] = b"\x8E\xD0"

    # mov $0x7C00, %sp
    boot[9] = 0xBC
    struct.pack_into("<H", boot, 10, 0x7C00)

    # ---------------------------------------------------------
    # Set up Disk Address Packet (DAP) for INT 0x13 AH=42h
    # DAP lives at linear 0x7C20, so DS:SI = 0x0000:0x7C20
    # ---------------------------------------------------------
    dap_off = 0x7C20

    # mov $dap_off, %si
    boot[12:15] = b"\xBE" + struct.pack("<H", dap_off)

    # ---------------------------------------------------------
    # DAP structure (16 bytes at 0x7C20)
    # ---------------------------------------------------------
    # Byte 0: packet size = 0x10
    boot[dap_off] = 0x10
    # Byte 1: reserved = 0
    boot[dap_off + 1] = 0x00
    # Byte 2-3: sector count (patched by build script)
    struct.pack_into("<H", boot, dap_off + 2, stub_sectors)
    # Byte 4-5: destination offset = 0x0000
    boot[dap_off + 4] = 0x00
    boot[dap_off + 5] = 0x00
    # Byte 6-7: destination segment = 0x0800  (linear 0x8000)
    boot[dap_off + 6] = 0x00
    boot[dap_off + 7] = 0x08
    # Byte 8-15: LBA = 1
    struct.pack_into("<Q", boot, dap_off + 8, 1)

    # mov $0x42, %ah
    boot[15:17] = b"\xB4\x42"

    # int $0x13
    boot[17:19] = b"\xCD\x13"

    # jc error_hang  (skip the far jump on error)
    boot[19] = 0x72
    boot[20] = 0x05  # skip 5 bytes (the far jump)

    # jmp far 0x0800:0x0000
    boot[21] = 0xEA
    struct.pack_into("<I", boot, 22, 0x00000800)  # offset=0, segment=0x0800

    # error_hang: infinite loop
    boot[26] = 0xEB
    boot[27] = 0xFE  # jmp .

    # Boot signature at 0x01FE
    boot[510] = 0x55
    boot[511] = 0xAA

    return bytes(boot)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print("Usage: generate_bootsector.py <stub_sectors>")
        sys.exit(1)

    stub_sectors = int(sys.argv[1])
    data = generate_bootsector(stub_sectors)

    with open("boot/bootsector.bin", "wb") as f:
        f.write(data)

    print(f"Generated boot sector: {len(data)} bytes, {stub_sectors} stub sectors")

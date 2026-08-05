import struct
import sys
import os

def patch_elf(kernel_path):
    with open(kernel_path, 'rb') as f:
        data = bytearray(f.read())

    # Parse ELF64 header
    magic = data[0:4]
    assert magic == b'\x7fELF', "Not an ELF file"
    assert data[4] == 2, "Not 64-bit ELF"
    assert data[5] == 1, "Not little-endian"

    e_phoff = struct.unpack_from('<Q', data, 32)[0]
    e_phentsize = struct.unpack_from('<H', data, 54)[0]
    e_phnum = struct.unpack_from('<H', data, 56)[0]
    e_shoff = struct.unpack_from('<Q', data, 40)[0]
    e_shentsize = struct.unpack_from('<H', data, 58)[0]
    e_shnum = struct.unpack_from('<H', data, 60)[0]
    e_shstrndx = struct.unpack_from('<H', data, 62)[0]

    # PVH note data: namesz=4, descsz=8, type=6, name="QEMU", desc=0x100000
    note_data = struct.pack('<III', 4, 8, 6) + b'QEMU' + struct.pack('<Q', 0x100000)
    note_size = len(note_data)
    note_align = 4

    # Align note offset to note_align
    file_end = len(data)
    note_offset = file_end
    if note_offset % note_align != 0:
        note_offset += note_align - (note_offset % note_align)

    # Pad file to note_offset
    if note_offset > file_end:
        data.extend(b'\x00' * (note_offset - file_end))

    # Append note data
    data.extend(note_data)

    # Now add a PT_NOTE program header entry
    # PT_NOTE = 4
    # Program header entry format for ELF64 (56 bytes):
    # p_type(4) p_flags(4) p_offset(8) p_vaddr(8) p_paddr(8) p_filesz(8) p_memsz(8) p_align(8)
    ph_entry = struct.pack('<IIQQQQQQ',
        4,          # p_type = PT_NOTE
        0,          # p_flags
        note_offset,  # p_offset
        0,          # p_vaddr
        0,          # p_paddr
        note_size,  # p_filesz
        note_size,  # p_memsz
        4,          # p_align
    )

    # Insert program header entry right after existing entries
    ph_table_end = e_phoff + e_phentsize * e_phnum
    data[ph_table_end:ph_table_end] = ph_entry

    # Update e_phnum
    struct.pack_into('<H', data, 56, e_phnum + 1)

    # Now add a section header for .note.qemu
    # First, find the .shstrtab section to extend it with the new name
    shstrtab_sh_offset = e_shoff + e_shstrndx * e_shentsize
    shstrtab_offset = struct.unpack_from('<Q', data, shstrtab_sh_offset + 24)[0]
    shstrtab_size = struct.unpack_from('<Q', data, shstrtab_sh_offset + 32)[0]

    # Read original shstrtab content
    original_shstrtab = bytes(data[shstrtab_offset:shstrtab_offset + shstrtab_size])

    # New section name
    new_name = b'.note.qemu\x00'
    new_name_offset_in_shstrtab = len(original_shstrtab)

    # Create extended shstrtab: original + new name
    extended_shstrtab = original_shstrtab + new_name

    # Append extended shstrtab at the end of the file
    new_shstrtab_offset = len(data)
    data.extend(extended_shstrtab)

    # Update the .shstrtab section header to point to the new location and size
    struct.pack_into('<Q', data, shstrtab_sh_offset + 24, new_shstrtab_offset)
    struct.pack_into('<Q', data, shstrtab_sh_offset + 32, len(extended_shstrtab))

    # Now add the new section header for .note.qemu
    # Section header format for ELF64 (64 bytes):
    # sh_name(4) sh_type(4) sh_flags(8) sh_addr(8) sh_offset(8) sh_size(8)
    # sh_link(4) sh_info(4) sh_addralign(8) sh_entsize(8)
    new_sh_offset = e_shoff + e_shentsize * e_shnum

    # SHT_NOTE = 7
    # SHF_ALLOC = 0x2
    section_header = struct.pack('<IIQQQQIIQQ',
        new_name_offset_in_shstrtab,  # sh_name
        7,                            # sh_type = SHT_NOTE
        0,                            # sh_flags (no flags for note)
        0,                            # sh_addr
        note_offset,                  # sh_offset
        note_size,                    # sh_size
        0,                            # sh_link
        0,                            # sh_info
        4,                            # sh_addralign
        0,                            # sh_entsize
    )

    # Insert section header at the end of the section header table
    # We need to insert it right after existing entries
    # The section header table is at e_shoff, has e_shnum entries
    # We insert at e_shoff + e_shentsize * e_shnum
    # But this might overlap with section data if the section header table
    # is at the end of the file. Let's append instead.
    # Since we already extended the file with the shstrtab, we need to
    # insert the section header before the shstrtab extension.

    # Actually, the simplest approach: append the new section header at the
    # end of the file (after the extended shstrtab) and update e_shoff
    # if needed. But that would change e_shoff which could break things.

    # Better approach: insert the new section header right after the existing
    # section headers, and shift the section data that follows.
    # But that's complex and error-prone.

    # Simplest approach: just append the new section header at the end of
    # the file and update e_shnum. The section header table doesn't need
    # to be contiguous with the section data.

    # Wait, actually the section header table IS contiguous. The ELF spec
    # says section headers are stored sequentially starting at e_shoff.
    # But we can append a new entry at the end of the existing section
    # header table as long as it doesn't overlap with section data.

    # The section header table ends at e_shoff + e_shentsize * e_shnum.
    # After that, the file might have other data (like our appended note
    # data and shstrtab). So we can't just append at the end.

    # Let me insert the new section header right after the existing ones.
    # The section header table ends at:
    sh_table_end = e_shoff + e_shentsize * e_shnum

    # Insert the new section header entry
    data[sh_table_end:sh_table_end] = section_header

    # Update e_shnum
    struct.pack_into('<H', data, 60, e_shnum + 1)

    # Write the patched file
    with open(kernel_path, 'wb') as f:
        f.write(data)

    print(f"Patched {kernel_path} with PVH note")
    print(f"  Note offset: 0x{note_offset:x}, size: {note_size}")
    print(f"  New phnum: {e_phnum + 1}")
    print(f"  New shnum: {e_shnum + 1}")

if __name__ == '__main__':
    kernel_path = sys.argv[1] if len(sys.argv) > 1 else 'target/x86_64-unknown-none/debug/lunar-kernel'
    patch_elf(kernel_path)
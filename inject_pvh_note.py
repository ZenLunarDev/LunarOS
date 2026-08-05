import struct
import sys
import os

def patch_elf(kernel_path):
    with open(kernel_path, 'rb') as f:
        data = bytearray(f.read())

    assert data[0:4] == b'\x7fELF', "Not an ELF file"
    assert data[4] == 2, "Not 64-bit ELF"
    assert data[5] == 1, "Not little-endian"

    e_phoff = struct.unpack_from('<Q', data, 32)[0]
    e_phentsize = struct.unpack_from('<H', data, 54)[0]
    e_phnum = struct.unpack_from('<H', data, 56)[0]
    e_shoff = struct.unpack_from('<Q', data, 40)[0]
    e_shentsize = struct.unpack_from('<H', data, 58)[0]
    e_shnum = struct.unpack_from('<H', data, 60)[0]
    e_shstrndx = struct.unpack_from('<H', data, 62)[0]

    note_data = struct.pack('<III', 4, 4, 18) + b'Xen\x00' + struct.pack('<I', 0x100000)
    note_size = len(note_data)

    shstrtab_sh = e_shoff + e_shstrndx * e_shentsize
    shstrtab_file_offset = struct.unpack_from('<Q', data, shstrtab_sh + 24)[0]
    shstrtab_size = struct.unpack_from('<Q', data, shstrtab_sh + 32)[0]
    original_shstrtab = bytes(data[shstrtab_file_offset:shstrtab_file_offset + shstrtab_size])

    new_name = b'.note.qemu\x00'
    new_name_offset_in_shstrtab = len(original_shstrtab)
    extended_shstrtab = original_shstrtab + new_name

    ph_table_end = e_phoff + e_phentsize * e_phnum
    sh_table_end = e_shoff + e_shentsize * e_shnum

    note_file_offset = len(data)

    data.extend(note_data)

    new_shstrtab_offset = len(data)
    data.extend(extended_shstrtab)

    struct.pack_into('<Q', data, shstrtab_sh + 24, new_shstrtab_offset)
    struct.pack_into('<Q', data, shstrtab_sh + 32, len(extended_shstrtab))

    section_header = struct.pack('<IIQQQQIIQQ',
        new_name_offset_in_shstrtab,
        7,
        0,
        0,
        note_file_offset,
        note_size,
        0,
        0,
        4,
        0,
    )
    data[sh_table_end:sh_table_end + len(section_header)] = section_header

    ph_entry = struct.pack('<IIQQQQQQ',
        4,
        0,
        note_file_offset,
        0,
        0,
        note_size,
        note_size,
        4,
    )
    data[ph_table_end:ph_table_end + len(ph_entry)] = ph_entry

    struct.pack_into('<H', data, 56, e_phnum + 1)
    struct.pack_into('<H', data, 60, e_shnum + 1)

    with open(kernel_path, 'wb') as f:
        f.write(data)

    print('Patched %s' % kernel_path)
    print('  Note offset: 0x%x, size: %d' % (note_file_offset, note_size))
    print('  New phnum: %d' % (e_phnum + 1))
    print('  New shnum: %d' % (e_shnum + 1))

if __name__ == '__main__':
    workspace = os.path.dirname(os.path.abspath(__file__))
    kernel = os.path.join(workspace, "target", "x86_64-unknown-none", "debug", "lunar-kernel")

    if not os.path.exists(kernel):
        print('Building kernel...')
        import subprocess
        subprocess.run(['cargo', 'build', '--target', 'x86_64-unknown-none'], check=True, cwd=workspace)

    patch_elf(kernel)
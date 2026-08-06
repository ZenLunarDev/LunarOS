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
    e_entry = struct.unpack_from('<Q', data, 24)[0]

    ph_table_end = e_phoff + e_phentsize * e_phnum
    sh_table_end = e_shoff + e_shentsize * e_shnum

    note_name = b'Xen\x00'
    note_desc = struct.pack('<Q', e_entry)
    note_data = struct.pack('<III', len(note_name), len(note_desc), 18) + note_name + note_desc
    note_size = len(note_data)

    new_name = b'.note.qemu\x00'
    new_name_offset_in_shstrtab = 0  # will be set after extending shstrtab

    shstrtab_sh = e_shoff + e_shstrndx * e_shentsize
    shstrtab_file_offset = struct.unpack_from('<Q', data, shstrtab_sh + 24)[0]
    shstrtab_size = struct.unpack_from('<Q', data, shstrtab_sh + 32)[0]
    original_shstrtab = bytes(data[shstrtab_file_offset:shstrtab_file_offset + shstrtab_size])

    for i in range(e_shnum):
        sh_offset = e_shoff + i * e_shentsize
        sh_name = struct.unpack_from('<I', data, sh_offset)[0]
        if sh_name < len(original_shstrtab):
            name_end = original_shstrtab.find(b'\x00', sh_name)
            if name_end == -1:
                continue
            section_name = original_shstrtab[sh_name:name_end].decode('utf-8', errors='replace')
            if section_name == '.note.qemu':
                existing_note_offset = struct.unpack_from('<Q', data, sh_offset + 24)[0]
                existing_note_size = struct.unpack_from('<Q', data, sh_offset + 32)[0]
                if existing_note_offset + existing_note_size <= len(data):
                    existing_note = bytes(data[existing_note_offset:existing_note_offset + existing_note_size])
                    expected = struct.pack('<III', len(note_name), len(note_desc), 18) + note_name + note_desc
                    if existing_note == expected:
                        print('PVH note already correctly applied, skipping injection.')
                        return
                break

    extended_shstrtab = original_shstrtab + new_name
    new_shstrtab_size = len(extended_shstrtab)
    new_name_offset_in_shstrtab = shstrtab_size

    total_extra = e_shentsize + note_size + (new_shstrtab_size - shstrtab_size)

    old_len = len(data)
    data.extend(b'\x00' * total_extra)
    data[sh_table_end + total_extra:old_len + total_extra] = data[sh_table_end:old_len]
    data[sh_table_end:sh_table_end + total_extra] = b'\x00' * total_extra

    new_shstrtab_offset = shstrtab_file_offset + total_extra
    data[new_shstrtab_offset:new_shstrtab_offset + new_shstrtab_size] = extended_shstrtab

    struct.pack_into('<Q', data, shstrtab_sh + 24, new_shstrtab_offset)
    struct.pack_into('<Q', data, shstrtab_sh + 32, new_shstrtab_size)

    note_file_offset = sh_table_end + e_shentsize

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

    data[note_file_offset:note_file_offset + note_size] = note_data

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

    for i in range(e_shnum):
        sh_offset = e_shoff + i * e_shentsize
        sh_offset_field = struct.unpack_from('<Q', data, sh_offset + 24)[0]
        if sh_offset_field >= sh_table_end:
            struct.pack_into('<Q', data, sh_offset + 24, sh_offset_field + total_extra)

    for i in range(e_phnum):
        ph_offset = e_phoff + i * e_phentsize
        p_offset_field = struct.unpack_from('<Q', data, ph_offset + 8)[0]
        if p_offset_field >= sh_table_end:
            struct.pack_into('<Q', data, ph_offset + 8, p_offset_field + total_extra)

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

import struct
with open('boot/stub.o', 'rb') as f:
    data = f.read()

num_sections = struct.unpack('<H', data[2:4])[0]
opt_hdr_size = struct.unpack('<H', data[16:18])[0]
sh_offset = 20 + opt_hdr_size

sections = []
for i in range(num_sections):
    off = sh_offset + i * 40
    raw = data[off:off+40]
    name = raw[0:8].rstrip(b'\x00').decode('ascii', errors='replace')
    fsize = struct.unpack('<I', raw[16:20])[0]
    foff = struct.unpack('<I', raw[20:24])[0]
    nreloc = struct.unpack('<H', raw[32:34])[0]
    reloc_off = struct.unpack('<I', raw[24:28])[0]
    sections.append((name, fsize, foff, nreloc, reloc_off))

# Parse symbol table
symtab_ptr = struct.unpack('<I', data[8:12])[0]
num_syms = struct.unpack('<I', data[12:16])[0]
strtab_ptr = symtab_ptr + num_syms * 18

symbols = {}
for i in range(num_syms):
    off = symtab_ptr + i * 18
    name_bytes = data[off:off+8]
    value = struct.unpack('<I', data[off+8:off+12])[0]
    sec_num = struct.unpack('<H', data[off+12:off+14])[0]
    
    if name_bytes[:4] == b'\x00\x00\x00\x00':
        name_idx = struct.unpack('<I', name_bytes[4:8])[0]
        str_off = strtab_ptr + name_idx
        end = data.find(b'\x00', str_off)
        name = data[str_off:end].decode('ascii', errors='replace')
    else:
        name = name_bytes.rstrip(b'\x00').decode('ascii', errors='replace')
    
    if name:
        symbols[i] = (name, sec_num, value)

# Build flat binary layout
sec_offset = 0
sec_map = {}
for name, fsize, foff, nreloc, reloc_off in sections:
    if fsize > 0:
        sec_map[name] = sec_offset
        sec_offset += fsize

# Add .bss at aligned address
bss_align = 0x1000
sec_map['.bss'] = (sec_offset + bss_align - 1) & ~(bss_align - 1)

# Print flat binary layout
print('Flat binary layout:')
for name, fsize, foff, nreloc, reloc_off in sections:
    if fsize > 0:
        print(f'  {name}: offset=0x{sec_map[name]:x}, size=0x{fsize:x}')
print(f'  .bss: offset=0x{sec_map[".bss"]:x}, size=0x3040')

# Dump first 10 relocations
name, fsize, foff, nreloc, reloc_off = sections[0]
print(f'\nRelocations in .text ({nreloc} total):')
for j in range(nreloc):
    roff = reloc_off + j * 10
    raw = data[roff:roff+10]
    rva = struct.unpack('<I', raw[0:4])[0]
    sym_idx = struct.unpack('<I', raw[4:8])[0]
    type_ = struct.unpack('<H', raw[8:10])[0]
    
    sym_name = symbols.get(sym_idx, (f'#{sym_idx}', 0, 0))[0]
    print(f'  {j}: offset=0x{rva:x} sym={sym_name} type=0x{type_:04x}')

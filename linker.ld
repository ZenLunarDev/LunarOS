ENTRY(_start)
OUTPUT_FORMAT(elf64-x86-64)

PHDRS
{
    text PT_LOAD FLAGS(5);
    note PT_NOTE FLAGS(0);
}

SECTIONS
{
    . = 1M;

    .text : ALIGN(4K)
    {
        *(.text)
        *(.text.*)
    } :text

    .rodata : ALIGN(4K)
    {
        *(.rodata)
        *(.rodata.*)
    } :text

    .data : ALIGN(4K)
    {
        *(.data)
        *(.data.*)
    } :text

    .bss : ALIGN(4K)
    {
        *(COMMON)
        *(.bss)
        *(.bss.*)
    } :text

    .note.qemu : ALIGN(4K)
    {
        LONG(4)
        LONG(8)
        LONG(6)
        ASCIZ("QEMU")
        QUAD(0x100000)
    } :note

    /DISCARD/ :
    {
        *(.comment)
        *(.note.*)
    }
}
ENTRY(_start)
OUTPUT_FORMAT(elf32-i386)
OUTPUT_ARCH(i386)

SECTIONS
{
    . = 0x7C00;
    .text : ALIGN(1)
    {
        *(.text)
        *(.text.*)
    }
    .sig : ALIGN(1)
    {
        SHORT(0xAA55)
    }
}

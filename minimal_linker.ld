ENTRY(_start)
OUTPUT_FORMAT(elf64-x86-64)

SECTIONS
{
    . = 1M;
    .text : ALIGN(4K)
    {
        *(.text)
        *(.text.*)
    }
}

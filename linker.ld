ENTRY(kernel_start)
OUTPUT_FORMAT(elf64-x86-64)

SECTIONS
{
    . = 1M;

    .got : ALIGN(8)
    {
        *(.got)
        *(.got.plt)
    }

    .text : ALIGN(4K)
    {
        *(.text)
        *(.text.*)
    }

    .rodata : ALIGN(4K)
    {
        *(.rodata)
        *(.rodata.*)
    }

    .eh_frame : ALIGN(4K)
    {
        *(.eh_frame)
        *(.eh_frame.*)
    }

    .eh_frame_hdr : ALIGN(4K)
    {
        *(.eh_frame_hdr)
        *(.eh_frame_hdr.*)
    }

    .data : ALIGN(4K)
    {
        *(.data)
        *(.data.*)
    }

    .bss : ALIGN(4K)
    {
        *(COMMON)
        *(.bss)
        *(.bss.*)
    }

    /DISCARD/ :
    {
        *(.comment)
        *(.note.*)
    }
}

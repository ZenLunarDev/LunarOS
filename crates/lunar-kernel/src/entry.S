.code32
.section .text.entry
.global _start
.extern kernel_start

_start:
    cli
    cld

    movw $0x3F8, %dx
    movb $'A', %al
    .byte 0xEE
    movb $'\r', %al
    .byte 0xEE
    movb $'\n', %al
    .byte 0xEE

    movl $0x200000, %edi
    movl $0x300, %ecx
    xorl %eax, %eax
    rep stosl

    movl $0x00002010, 0x200000
    movl $0x00000000, 0x200004

    movl $0x00002020, 0x201000
    movl $0x00000000, 0x201004

    movl $0x202000, %edi
    movl $0x000000, %eax
    movl $0x83, %edx
    movl $512, %ecx
1:
    movl %eax, (%edi)
    movl $0x00000000, 4(%edi)
    addl $0x200000, %eax
    addl $8, %edi
    decl %ecx
    jnz 1b

    movl $0x200000, %eax
    movl %eax, %cr3

    movl %cr4, %eax
    orl $0x20, %eax
    movl %eax, %cr4

    movl $0xC0000080, %ecx
    rdmsr
    orl $0x100, %eax
    wrmsr

    movl %cr0, %eax
    orl $0x80000000, %eax
    movl %eax, %cr0

    lgdt gdt_descriptor

    .byte 0xEA
    .long kernel_start
    .word 0x08

.section .data
.align 8
gdt_descriptor:
    .word gdt_end - gdt - 1
    .long gdt
    .word 0

.align 8
gdt:
    .quad 0
    .quad 0x0020990000000000
    .quad 0x0000920000000000
gdt_end:

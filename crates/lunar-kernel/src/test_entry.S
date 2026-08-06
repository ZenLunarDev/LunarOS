.code64
.section .text
.global _start

_start:
    mov $0x3F8, %dx
    mov $'A', %al
    out %al, %dx

hang:
    hlt
    jmp hang

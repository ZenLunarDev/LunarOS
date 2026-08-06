void _start() {
    __asm__ volatile (
        "cli\n\t"
        "xor %ax, %ax\n\t"
        "mov %ax, %ds\n\t"
        "mov %ax, %es\n\t"
        "mov %ax, %ss\n\t"
        "mov $0x7C00, %sp\n\t"
        "sti\n\t"
        "hlt\n\t"
        "jmp .\n\t"
    );
}

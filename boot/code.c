void _start() {
    __asm__ volatile (
        "cli\n\t"
        "hlt\n\t"
        "jmp .\n\t"
    );
}

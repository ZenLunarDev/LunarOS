__attribute__((naked))
void _start(void) {
    __asm__ volatile (
        "ljmp $0x08, $0\n\t"
    );
}

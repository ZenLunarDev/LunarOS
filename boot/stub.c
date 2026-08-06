#include <stdint.h>

#define KERNEL_LOAD_ADDR 0x100000
#define STUB_LOAD_ADDR  0x8000

extern uint32_t stub_size;
extern uint32_t kernel_size;

struct gdt_entry {
    uint16_t limit_low;
    uint16_t base_low;
    uint8_t  base_middle;
    uint8_t  access;
    uint8_t  granularity;
    uint8_t  base_high;
} __attribute__((packed));

struct gdt_ptr {
    uint16_t limit;
    uint32_t base;
} __attribute__((packed));

static struct gdt_entry gdt[5];
static struct gdt_ptr   gp;

static void gdt_set_gate(int num, uint32_t base, uint32_t limit, uint8_t access, uint8_t gran) {
    gdt[num].limit_low   = (uint16_t)(limit & 0xFFFF);
    gdt[num].base_low    = (uint16_t)(base & 0xFFFF);
    gdt[num].base_middle = (uint8_t)((base >> 16) & 0xFF);
    gdt[num].access      = access;
    gdt[num].granularity = gran;
    gdt[num].base_high   = (uint8_t)((base >> 24) & 0xFF);
}

void setup_gdt(void) {
    gp.limit = (uint16_t)(sizeof(gdt) - 1);
    gp.base  = (uint32_t)&gdt;

    gdt_set_gate(0, 0, 0,      0x00, 0x00);
    gdt_set_gate(1, 0, 0xFFFFF, 0x9A, 0xCF);
    gdt_set_gate(2, 0, 0xFFFFF, 0x92, 0xCF);
    gdt_set_gate(3, 0, 0,      0x9A, 0x20);
    gdt_set_gate(4, 0, 0,      0x92, 0x00);

    __asm__ volatile (
        "lgdt %0\n\t"
        : : "m"(gp) : "memory"
    );
}

void copy_kernel(void) {
    uint32_t *src = (uint32_t *)(STUB_LOAD_ADDR + stub_size);
    uint32_t *dst = (uint32_t *)KERNEL_LOAD_ADDR;
    uint32_t words = (kernel_size + 3) / 4;
    for (uint32_t i = 0; i < words; i++) {
        dst[i] = src[i];
    }
}

static uint64_t pml4[512] __attribute__((aligned(16)));
static uint64_t pdpt[512] __attribute__((aligned(16)));
static uint64_t pd[512]   __attribute__((aligned(16)));

void setup_paging(void) {
    for (int i = 0; i < 512; i++) {
        pml4[i] = 0;
        pdpt[i] = 0;
        pd[i] = 0;
    }

    pml4[0] = (uint64_t)pdpt | 0x03;
    pdpt[0] = (uint64_t)pd | 0x03;

    for (int i = 0; i < 512; i++) {
        pd[i] = (uint64_t)(i * 0x200000) | 0x83;
    }
}

void enable_long_mode(void) {
    __asm__ volatile (
        "mov %0, %%eax\n\t"
        "mov %%eax, %%cr3\n\t"
        : : "r"(pml4) : "eax", "memory"
    );

    __asm__ volatile (
        "mov %%cr4, %%eax\n\t"
        "orl $0x20, %%eax\n\t"
        "mov %%eax, %%cr4\n\t"
        : : : "eax", "memory"
    );

    uint32_t eax, edx;
    __asm__ volatile (
        "rdmsr\n\t"
        : "=a"(eax), "=d"(edx)
        : "c"(0xC0000080)
        : "memory"
    );
    eax |= 0x100;
    __asm__ volatile (
        "wrmsr\n\t"
        : : "a"(eax), "d"(edx), "c"(0xC0000080)
        : "memory"
    );

    __asm__ volatile (
        "mov %%cr0, %%eax\n\t"
        "orl $0x80000000, %%eax\n\t"
        "mov %%eax, %%cr0\n\t"
        : : : "eax", "memory"
    );
}

__attribute__((naked))
void _start(void) {
    __asm__ volatile (
        "mov $0x10, %%ax\n\t"
        "mov %%ax, %%ds\n\t"
        "mov %%ax, %%es\n\t"
        "mov %%ax, %%fs\n\t"
        "mov %%ax, %%gs\n\t"
        "mov %%ax, %%ss\n\t"
        "movl $0x200000, %%esp\n\t"
        "call _setup_gdt\n\t"
        "call _copy_kernel\n\t"
        "call _setup_paging\n\t"
        "call _enable_long_mode\n\t"
        "movl $0x100000, %%eax\n\t"
        "ljmp $0x08, $1f\n\t"
        "1:\n\t"
        ".byte 0x8E, 0xD8\n\t"
        ".byte 0x8E, 0xC0\n\t"
        ".byte 0x8E, 0xD0\n\t"
        ".byte 0x8E, 0xE0\n\t"
        ".byte 0x8E, 0xE8\n\t"
        ".byte 0x48, 0xBC, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00, 0x00\n\t"
        ".byte 0xFF, 0xE0\n\t"
        : : : "memory"
    );
}

uint32_t stub_size   __attribute__((section(".data"))) = 0;
uint32_t kernel_size  __attribute__((section(".data"))) = 0;

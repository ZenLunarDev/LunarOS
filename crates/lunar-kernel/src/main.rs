#![no_std]
#![no_main]

#[link_section = ".multiboot_header"]
#[used]
static MULTIBOOT_HEADER: [u32; 3] = [
    0x1BADB002,
    0x00000003,
    0xE4424FFB,
];

#[no_mangle]
pub extern "C" fn _start() -> ! {
    unsafe {
        lunar_kernel::init();
    }

    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}
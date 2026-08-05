#![no_std]
#![no_main]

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
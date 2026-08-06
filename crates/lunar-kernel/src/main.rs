#![no_std]
#![no_main]

#[no_mangle]
pub extern "C" fn kernel_start() -> ! {
    unsafe {
        core::arch::asm!("mov rsp, {}", in(reg) STACK_TOP);
        lunar_hal::serial::write_str("RSP set\r\n");
        lunar_hal::serial::init();
        lunar_hal::serial::write_str("LunarOS booting...\r\n");
        lunar_kernel::init();
        lunar_hal::serial::write_str("Kernel initialized. Starting scheduler...\r\n");
    }

    loop {
        unsafe {
            lunar_arch::halt();
        }
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    lunar_kernel::panic::handle(info);
}

/// Stack top address for the kernel stack.
static STACK_TOP: usize = 0x300000;

#![no_std]
#![no_main]

#[no_mangle]
pub extern "C" fn kernel_start() -> ! {
    unsafe {
        core::arch::asm!("mov rsp, {}", in(reg) STACK_TOP);
        
        let msg = b"RSP set\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
        
        let msg = b"About to call interrupt::init\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
        
        lunar_kernel::interrupt::init();
        
        let msg = b"Interrupt init done\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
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

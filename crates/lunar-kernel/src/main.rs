#![no_std]
#![no_main]

use core::arch::asm;

#[no_mangle]
pub extern "C" fn kernel_start() -> ! {
    unsafe {
        asm!("mov rsp, {}", in(reg) 0x300000usize);
        asm!("and rsp, -16");
        
        let msg = b"RSP set\r\n";
        for &b in msg {
            asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
        
        let ver = lunar_kernel::interrupt::test_func();
        let msg = b"test_func returned: ";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
        let msg = b"42\r\n";
        for &b in msg {
            core::arch::asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
        
        lunar_kernel::interrupt::init();
        
        let msg = b"Interrupt init done\r\n";
        for &b in msg {
            asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
        
        let ver = lunar_kernel::VERSION;
        let msg = b"Version: ";
        for &b in msg {
            asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
        for &b in ver.as_bytes() {
            asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
        }
        let msg = b"\r\n";
        for &b in msg {
            asm!("out dx, al", in("al") b, in("dx") 0x3F8u16, options(nostack, preserves_flags));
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

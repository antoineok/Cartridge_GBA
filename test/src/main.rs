#![no_std]
#![no_main]

mod video;

use core::arch::global_asm;
use core::panic::PanicInfo;

global_asm!(include_str!("bootstrap.S"));

unsafe extern "C" {
    fn gba_halt() -> !;
}

#[unsafe(no_mangle)]
pub extern "C" fn gba_main(_r15: u32, _r14: u32, _r13: u32) -> ! {

    video::dinit();
    video::dclear(0x001F);
    video::drect(20, 20, 100, 80, video::C_INVERT);

    if video::dgetpixel(25, 25) != 0x7FE0 {
        video::dclear(0x7C00); // Blue = test failed
    }

    unsafe { gba_halt() }
}


#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {

    unsafe { gba_halt() }
}
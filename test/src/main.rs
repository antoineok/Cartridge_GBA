#![no_std]
#![no_main]

mod font;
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
    let Ok(font) = font::GbfFont::parse(video::FONT) else {
        video::dclear(0x7C00);
        unsafe { gba_halt() }
    };
    video::dclear(0x001F);
    video::drect(20, 20, 100, 80, video::C_INVERT);

    if video::dgetpixel(25, 25) != 0x7FE0 {
        video::dclear(0x7C00); // Blue = test failed
        video::dtext(&font, 8, 8, "Color Pixel FAIL", 0x001F, video::C_NONE);
        unsafe { gba_halt() }
    }

    video::dtext(
        &font,
        8,
        8,
        "GBA UNIKERNEL\n\nHello, Game Boy!\nSpleen 6x12",
        0x0000,
        video::C_NONE,
    );

    unsafe { gba_halt() }
}


#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {

    unsafe { gba_halt() }
}
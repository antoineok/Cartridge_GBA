use core::fmt::{self, Write};
use core::panic::PanicInfo;
use crate::font::GbfFont;
use crate::{gba_halt, video};
use crate::video::FONT;

struct PanicWriter<'f, 'd> {
	font: &'f GbfFont<'d>,
	x: i32,
	y: i32,
}

impl fmt::Write for PanicWriter<'_, '_> {
	fn write_str(&mut self, s: &str) -> fmt::Result {
		let width = i32::from(self.font.width());
		let height = i32::from(self.font.height());

		for ch in s.chars() {
			if ch == '\r' {
				continue;
			}

			if ch == '\n' || self.x + width > 232 {
				self.x = 8;
				self.y += height;
			}

			if ch == '\n' {
				continue;
			}

			if self.y + height > 160 {
				break;
			}

			video::dchar(
				self.font,
				self.x,
				self.y,
				ch,
				0x7FFF,
				video::C_NONE,
			);

			self.x += width;
		}

		Ok(())
	}
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
	video::dinit();
	video::dclear(0x7C00); // Blue

	if let Ok(font) = GbfFont::parse(FONT) {
		video::dtext(
			&font,
			8,
			8,
			":( KERNEL PANIC",
			0x7FFF,
			video::C_NONE,
		);

		let mut writer = PanicWriter {
			font: &font,
			x: 8,
			y: 32,
		};

		let _ = write!(
			writer,
			"{}",
			info.message(),
		);

		if let Some(location) = info.location() {
			let _ = write!(
				writer,
				"\n\nAT {}:{}:{}",
				location.file(),
				location.line(),
				location.column(),
			);
		}
	}

	unsafe { gba_halt() }
}
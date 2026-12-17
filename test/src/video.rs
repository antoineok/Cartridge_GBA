const SCREEN_WIDTH: usize = 240;
const SCREEN_HEIGHT: usize = 160;
const VRAM: *mut u16 = 0x06000000 as *mut u16;

pub(super) const C_INVERT: u16 = 0xFFFE;
pub(super) const C_NONE: u16 = 0xFFFF;

pub const FONT: &[u8] =
	include_bytes!("../assets/fonts/spleen-6x12.bin");

pub(super) fn dinit() {
	unsafe {
		core::ptr::write_volatile(
			0x04000000 as *mut u16,
			0x0403,
		);
	}
}

pub(super) fn dclear(color: u16) {
	if color > 0x7FFF {
		return;
	}
	for offset in 0..SCREEN_WIDTH*SCREEN_HEIGHT{
		unsafe {
			VRAM.add(offset).write_volatile(color)
		}
	}
}

fn pixel_offset(x: i32, y: i32) -> Option<usize> {
	let x = usize::try_from(x).ok()?;
	let y = usize::try_from(y).ok()?;

	if x >= SCREEN_WIDTH || y >= SCREEN_HEIGHT {
		return None;
	}

	Some(y * SCREEN_WIDTH + x)
}

pub(super) fn dpixel(x: i32, y: i32, color: u16) {
	let Some(offset) = pixel_offset(x, y) else {
		return;
	};

	if color == C_NONE {
		return;
	}
	let mut color = color;
	if color == C_INVERT {
		let old_color = unsafe {
			VRAM.add(offset).read_volatile()
		};
		color = old_color ^ 0x7FFF;
	}

	unsafe {
		VRAM.add(offset).write_volatile(color);
	}
}

pub(super) fn dgetpixel(x: i32, y: i32) -> i32 {
	let Some(offset) = pixel_offset(x, y) else {
		return -1;
	};

	unsafe { VRAM.add(offset).read_volatile() as i32 }
}

pub(super) fn drect(
	x1: i16,
	y1: i16,
	x2: i16,
	y2: i16,
	color: u16,
) {
	if color == C_NONE {
		return;
	}
	let x1 = (x1 as i32).max(0);
	let y1 = (y1 as i32).max(0);
	let x2 = (x2 as i32).min(SCREEN_WIDTH as i32 - 1);
	let y2 = (y2 as i32).min(SCREEN_HEIGHT as i32 - 1);

	if x1 > x2 || y1 > y2 {
		return;
	}

	for y in y1..=y2 {
		for x in x1..=x2 {
			dpixel(x, y, color);
		}
	}
}

pub(super) fn dchar(
	font: &crate::font::GbfFont<'_>,
	x: i32,
	y: i32,
	ch: char,
	fg: u16,
	bg: u16,
) {
	let fallback_char = font.first() + font.fallback();
	let character =
		u8::try_from(ch as u32).unwrap_or(fallback_char);

	for gy in 0..usize::from(font.height()) {
		for gx in 0..usize::from(font.width()) {
			let color = if font.pixel(character, gx, gy) {
				fg
			} else {
				bg
			};

			dpixel(
				x.saturating_add(gx as i32),
				y.saturating_add(gy as i32),
				color,
			);
		}
	}
}

pub(super) fn dtext(
	font: &crate::font::GbfFont<'_>,
	x: i32,
	y: i32,
	text: &str,
	fg: u16,
	bg: u16,
) {
	let mut cursor_x = x;
	let mut cursor_y = y;

	for ch in text.chars() {
		match ch {
			'\n' => {
				cursor_x = x;
				cursor_y = cursor_y
					.saturating_add(i32::from(font.height()));
			}

			'\r' => {}

			_ => {
				dchar(
					font,
					cursor_x,
					cursor_y,
					ch,
					fg,
					bg,
				);

				cursor_x = cursor_x
					.saturating_add(i32::from(font.width()));
			}
		}
	}
}

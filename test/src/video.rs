const SCREEN_WIDTH: usize = 240;
const SCREEN_HEIGHT: usize = 160;
const VRAM: *mut u16 = 0x06000000 as *mut u16;

pub(super) const C_INVERT: u16 = 0xFFFE;
pub(super) const C_NONE: u16 = 0xFFFF;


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
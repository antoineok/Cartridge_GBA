/// Packs pixels into a continuous MSB-first bitstream.
/// Only the final byte is padded with zeros.
pub fn pack(pixels: &[bool]) -> Vec<u8> {
	let mut data = vec![0u8; pixels.len().div_ceil(8)];

	for (i, &pixel) in pixels.iter().enumerate() {
		if pixel {
			data[i / 8] |= 1 << (7 - (i % 8));
		}
	}

	data
}

/// Reads a pixel from an MSB-first packed bitmap.
/// Returns false if the index is outside the bitmap.
pub fn get_pixel(data: &[u8], bit_index: usize) -> bool {
	let Some(&byte) = data.get(bit_index / 8) else {
		return false;
	};

	(byte & (1 << (7 - (bit_index % 8)))) != 0
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn pack_empty() {
		assert_eq!(pack(&[]), Vec::<u8>::new());
	}

	#[test]
	fn pack_single_pixel() {
		assert_eq!(pack(&[true]), vec![0x80]);
		assert_eq!(pack(&[false]), vec![0x00]);
	}

	#[test]
	fn pack_full_byte() {
		let pixels = [
			true, false, true, true,
			false, false, true, false,
		];

		assert_eq!(pack(&pixels), vec![0xB2]);
	}

	#[test]
	fn pack_partial_byte() {
		let pixels = [
			true, false, true, true,
			false, false, true, false,
			true, true, false,
		];

		assert_eq!(pack(&pixels), vec![0xB2, 0xC0]);
	}

	#[test]
	fn pack_all_set() {
		assert_eq!(pack(&[true; 16]), vec![0xFF, 0xFF]);
	}

	#[test]
	fn pack_all_unset() {
		assert_eq!(pack(&[false; 16]), vec![0x00, 0x00]);
	}

	#[test]
	fn get_pixel_valid() {
		let data = [0xB2, 0xC0];

		let expected = [
			true, false, true, true,
			false, false, true, false,
			true, true, false, false,
		];

		for (i, &pixel) in expected.iter().enumerate() {
			assert_eq!(get_pixel(&data, i), pixel, "Pixel {i}");
		}
	}

	#[test]
	fn get_pixel_out_of_bounds() {
		assert!(!get_pixel(&[], 0));
		assert!(!get_pixel(&[0xFF], 8));
		assert!(!get_pixel(&[0xFF], usize::MAX));
	}

	#[test]
	fn pack_roundtrip() {
		let pixels: Vec<bool> = (0..100)
			.map(|i| i % 3 == 0 || i % 7 == 0)
			.collect();

		let packed = pack(&pixels);

		assert_eq!(packed.len(), pixels.len().div_ceil(8));

		for (i, &expected) in pixels.iter().enumerate() {
			assert_eq!(get_pixel(&packed, i), expected, "Pixel {i}");
		}
	}

	#[test]
	fn consecutive_glyphs_without_padding() {
		// Two 3x3 glyphs = 18 bits = 3 bytes.
		let first = [
			true, false, true,
			false, true, false,
			true, false, true,
		];

		let second = [
			false, true, false,
			true, false, true,
			false, true, false,
		];

		let pixels: Vec<bool> = first.into_iter()
			.chain(second)
			.collect();

		let packed = pack(&pixels);

		assert_eq!(packed, vec![0xAA, 0xAA, 0x80]);

		for (i, &expected) in pixels.iter().enumerate() {
			assert_eq!(get_pixel(&packed, i), expected);
		}
	}
}
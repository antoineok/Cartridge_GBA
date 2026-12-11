use crate::conv::error::FontError;

pub const GBF_MAGIC: [u8; 4] = *b"GBF\0";
pub const GBF_VERSION: u8 = 1;
pub const GBF_HEADER_SIZE: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontHeader {
	pub width: u8,
	pub height: u8,
	pub first: u8,
	pub last: u8,
	pub fallback: u8,
}

impl FontHeader {
	pub fn encode(&self) -> Result<[u8; GBF_HEADER_SIZE], FontError>{
		self.validate()?;
		let mut header = [0; GBF_HEADER_SIZE];
		header[..4].copy_from_slice(&GBF_MAGIC);
		header[4] = GBF_VERSION;
		header[5] = self.width;
		header[6] = self.height;
		header[7] = self.first;
		header[8] = self.last;
		header[9] = self.fallback;
		Ok(header)
	}

	pub fn decode(bytes: &[u8]) -> Result<Self, FontError> {
		if bytes.len() != GBF_HEADER_SIZE {
			return Err(FontError::HeaderTooShort);
		}
		if !bytes.starts_with(&GBF_MAGIC) {
			return Err(FontError::InvalidMagic);
		}
		let version = bytes[4];
		if version != GBF_VERSION {
			return Err(FontError::UnsupportedVersion);
		}
		let width = bytes[5];
		let height = bytes[6];
		let first = bytes[7];
		let last = bytes[8];
		let fallback = bytes[9];
		let decoded = Self {
			width,
			height,
			fallback,
			last,
			first,
		};
		decoded.validate()?;
		Ok(decoded)
	}

	fn validate(&self) -> Result<(), FontError> {
		if self.width == 0 || self.height == 0 {
			return Err(FontError::InvalidDimensions);
		}
		if self.first > self.last {
			return Err(FontError::InvalidRange);
		}
		if usize::from(self.fallback) >= self.glyph_count() {
			return Err(FontError::InvalidFallback);
		}
		Ok(())
	}

	pub fn glyph_count(&self) -> usize {
		self.last as usize - self.first as usize + 1
	}

	pub fn bitmap_size(&self) -> usize {
		let bits = self.width as usize
			* self.height as usize
			* self.glyph_count();

		(bits + 7) / 8
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn sample_header() -> FontHeader {
		FontHeader {
			width: 6,
			height: 12,
			first: 32,
			last: 126,
			fallback: 31,
		}
	}

	#[test]
	fn encode_valid() {
		let header = sample_header();

		assert_eq!(
			header.encode().unwrap(),
			[0x47, 0x42, 0x46, 0x00, 1, 6, 12, 32, 126, 31]
		);
	}

	#[test]
	fn decode_valid() {
		let bytes = [
			0x47, 0x42, 0x46, 0x00,
			1, 6, 12, 32, 126, 31,
		];

		assert_eq!(
			FontHeader::decode(&bytes),
			Ok(sample_header())
		);
	}

	#[test]
	fn roundtrip() {
		let original = sample_header();
		let encoded = original.encode().unwrap();
		let decoded = FontHeader::decode(&encoded).unwrap();

		assert_eq!(decoded, original);
	}

	#[test]
	fn invalid_magic() {
		let mut bytes = sample_header().encode().unwrap();
		bytes[0] = b'X';

		assert_eq!(
			FontHeader::decode(&bytes),
			Err(FontError::InvalidMagic)
		);
	}

	#[test]
	fn unsupported_version() {
		let mut bytes = sample_header().encode().unwrap();
		bytes[4] = 2;

		assert_eq!(
			FontHeader::decode(&bytes),
			Err(FontError::UnsupportedVersion)
		);
	}

	#[test]
	fn invalid_dimensions() {
		for (width, height) in [(0, 12), (6, 0), (0, 0)] {
			let header = FontHeader {
				width,
				height,
				..sample_header()
			};

			assert_eq!(
				header.encode(),
				Err(FontError::InvalidDimensions)
			);
		}
	}

	#[test]
	fn invalid_range() {
		let header = FontHeader {
			first: 127,
			last: 126,
			..sample_header()
		};

		assert_eq!(
			header.encode(),
			Err(FontError::InvalidRange)
		);
	}

	#[test]
	fn invalid_fallback() {
		let header = FontHeader {
			fallback: 95,
			..sample_header()
		};

		// Valid indices: 0..95
		assert_eq!(
			header.encode(),
			Err(FontError::InvalidFallback)
		);
	}

	#[test]
	fn decode_validates_metadata() {
		let mut bytes = sample_header().encode().unwrap();

		bytes[5] = 0;
		assert_eq!(
			FontHeader::decode(&bytes),
			Err(FontError::InvalidDimensions)
		);

		bytes[5] = 6;
		bytes[7] = 127;
		assert_eq!(
			FontHeader::decode(&bytes),
			Err(FontError::InvalidRange)
		);

		bytes[7] = 32;
		bytes[9] = 95;
		assert_eq!(
			FontHeader::decode(&bytes),
			Err(FontError::InvalidFallback)
		);
	}

	#[test]
	fn invalid_header_size() {
		let bytes = sample_header().encode().unwrap();

		assert_eq!(
			FontHeader::decode(&bytes[..9]),
			Err(FontError::HeaderTooShort)
		);

		// The decoder requires exactly 10 bytes.
		let mut extended = bytes.to_vec();
		extended.push(0);

		assert_eq!(
			FontHeader::decode(&extended),
			Err(FontError::HeaderTooShort)
		);
	}

	#[test]
	fn glyph_count_and_bitmap_size() {
		let header = sample_header();

		assert_eq!(header.glyph_count(), 95);
		assert_eq!(header.bitmap_size(), 855);
	}

	#[test]
	fn full_character_range() {
		let header = FontHeader {
			first: 0,
			last: 255,
			fallback: 255,
			..sample_header()
		};

		assert_eq!(header.glyph_count(), 256);
		assert_eq!(header.bitmap_size(), 2304);

		assert_eq!(
			FontHeader::decode(&header.encode().unwrap()),
			Ok(header)
		);
	}

	#[test]
	fn bitmap_size_rounds_up() {
		let header = FontHeader {
			width: 3,
			height: 3,
			first: 65,
			last: 65,
			fallback: 0,
		};

		// 9 bits require 2 bytes.
		assert_eq!(header.bitmap_size(), 2);
	}
}
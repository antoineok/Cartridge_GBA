#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GbfError {
	InvalidHeader,
	UnsupportedVersion,
	InvalidDimensions,
	InvalidRange,
	InvalidFallback,
	InvalidSize,
}

pub struct GbfFont<'a> {
	data: &'a [u8],
	width: u8,
	height: u8,
	first: u8,
	last: u8,
	fallback: u8,
}

impl<'a> GbfFont<'a> {
	pub fn parse(data: &'a [u8]) -> Result<Self, GbfError> {
		if data.len() < 10 {
			return Err(GbfError::InvalidSize);
		}

		if !data.starts_with(b"GBF\0") {
			return Err(GbfError::InvalidHeader);
		}
		if data[4] != 1 {
			return Err(GbfError::UnsupportedVersion);
		}
		let width = data[5];
		let height = data[6];
		if width == 0 || height == 0 {
			return Err(GbfError::InvalidDimensions);
		}
		let first = data[7];
		let last = data[8];
		if first > last {
			return Err(GbfError::InvalidRange);
		}
		let fallback = data[9];

		let glyph_count = usize::from(last - first) + 1;
		if usize::from(fallback) >= glyph_count {
			return Err(GbfError::InvalidFallback);
		}
		let total_bits =
			glyph_count * usize::from(width) * usize::from(height);

		let expected_size = 10 + total_bits.div_ceil(8);
		if data.len() != expected_size {
			return Err(GbfError::InvalidSize);
		}
		Ok(Self {
			data,
			width,
			height,
			first,
			last,
			fallback,
		})
	}

	pub fn width(&self) -> u8 {
		self.width
	}
	pub fn height(&self) -> u8 {
		self.height
	}



	pub fn pixel(
		&self,
		character: u8,
		x: usize,
		y: usize,
	) -> bool {
		let width = self.width as usize;
		let height = self.height as usize;

		if x >= width || y >= height {
			return false;
		}

		let glyph_index =
			if character >= self.first && character <= self.last {
				(character - self.first) as usize
			} else {
				self.fallback as usize
			};

		let bit_index =
			glyph_index * width * height
				+ y * width
				+ x;

		let byte_index = 10 + bit_index / 8;
		let mask = 0x80u8 >> (bit_index % 8);

		self.data[byte_index] & mask != 0
	}

	pub fn fallback(&self) -> u8 {
		self.fallback
	}

	pub fn last(&self) -> u8 {
		self.last
	}

	pub fn first(&self) -> u8 {
		self.first
	}
}
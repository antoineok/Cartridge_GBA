#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontError {
	HeaderTooShort,
	InvalidMagic,
	UnsupportedVersion,
	InvalidDimensions,
	InvalidRange,
	InvalidFallback,
	InvalidBitmapSize,
	InvalidPng,
	InvalidBdf,
	MissingGlyph,
}
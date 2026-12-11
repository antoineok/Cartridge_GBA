use crate::conv::error::FontError;
use crate::conv::header::{FontHeader, GBF_HEADER_SIZE};

/// A GBF font with its pixels already packed into bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Font {
    pub header: FontHeader,
    pub bitmap: Vec<u8>,
}

impl Font {
    pub fn new(header: FontHeader, bitmap: Vec<u8>) -> Result<Self, FontError> {
        // Encoding validates dimensions, character range, and fallback index.
        header.encode()?;

        if bitmap.len() != header.bitmap_size() {
            return Err(FontError::InvalidBitmapSize);
        }

        Ok(Self { header, bitmap })
    }

    /// Serialize as [10-byte GBF header][tightly packed bitmap].
    pub fn to_gbf(&self) -> Result<Vec<u8>, FontError> {
        // Revalidate because the fields are public and could have changed.
        let header = self.header.encode()?;
        if self.bitmap.len() != self.header.bitmap_size() {
            return Err(FontError::InvalidBitmapSize);
        }

        let mut bytes = Vec::with_capacity(GBF_HEADER_SIZE + self.bitmap.len());
        bytes.extend_from_slice(&header);
        bytes.extend_from_slice(&self.bitmap);
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header() -> FontHeader {
        FontHeader {
            width: 3,
            height: 3,
            first: 65,
            last: 66,
            fallback: 0,
        }
    }

    fn bitmap() -> Vec<u8> {
        // Two 3x3 glyphs: 18 alternating pixels, packed without glyph padding.
        vec![0xAA, 0xAA, 0x80]
    }

    #[test]
    fn new_accepts_packed_bitmap() {
        let font = Font::new(header(), bitmap()).unwrap();
        assert_eq!(font.header, header());
        assert_eq!(font.bitmap, bitmap());
    }

    #[test]
    fn new_rejects_wrong_bitmap_size() {
        for size in [0, 2, 4] {
            assert!(matches!(
                Font::new(header(), vec![0; size]),
                Err(FontError::InvalidBitmapSize)
            ));
        }
    }

    #[test]
    fn new_rejects_invalid_header() {
        let mut invalid = header();
        invalid.width = 0;
        assert!(matches!(
            Font::new(invalid, bitmap()),
            Err(FontError::InvalidDimensions)
        ));
    }

    #[test]
    fn gbf_serialization_matches_layout() {
        let font = Font::new(header(), bitmap()).unwrap();
        assert_eq!(
            font.to_gbf().unwrap(),
            vec![
                // Magic, version, width, height, first, last, fallback.
                0x47, 0x42, 0x46, 0x00, 1, 3, 3, 65, 66, 0,
                // Two glyphs, 18 contiguous bits.
                0xAA, 0xAA, 0x80,
            ]
        );
    }

    #[test]
    fn gbf_serialization_accepts_blank_bitmap() {
        let font = Font::new(header(), vec![0; 3]).unwrap();
        assert_eq!(&font.to_gbf().unwrap()[GBF_HEADER_SIZE..], &[0, 0, 0]);
    }

    #[test]
    fn gbf_serialization_revalidates_modified_header() {
        let mut font = Font::new(header(), bitmap()).unwrap();
        font.header.height = 0;
        assert_eq!(font.to_gbf(), Err(FontError::InvalidDimensions));
    }

    #[test]
    fn gbf_serialization_revalidates_modified_bitmap() {
        let mut font = Font::new(header(), bitmap()).unwrap();
        font.bitmap.push(0);
        assert_eq!(font.to_gbf(), Err(FontError::InvalidBitmapSize));
    }
}

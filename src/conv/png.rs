use std::io::Cursor;

use crate::conv::bitmap;
use crate::conv::error::FontError;
use crate::conv::font::Font;
use crate::conv::header::FontHeader;

/// How glyphs are arranged in a PNG sprite sheet.
///
/// Glyphs are read left-to-right, then top-to-bottom. The first cell is
/// (origin_x, origin_y), and `margin` is the gap between adjacent cells.
/// Each cell corresponds to one code point in the inclusive `first..=last`
/// range. `fallback` is a zero-based glyph index, NOT a character code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PngFontOptions {
    pub width: u8,
    pub height: u8,
    pub margin: u8,
    pub origin_x: u32,
    pub origin_y: u32,
    pub first: u8,
    pub last: u8,
    pub fallback: u8,
}

/// Treat near-black opaque pixels as foreground. Colored guides (red,
/// purple, etc.), white backgrounds, and transparent pixels are ignored.
fn is_ink(pixel: &[u8], color_type: png::ColorType) -> bool {
    match color_type {
        png::ColorType::Grayscale => pixel[0] < 64,
        png::ColorType::GrayscaleAlpha => pixel[0] < 64 && pixel[1] >= 128,
        png::ColorType::Rgb => pixel[..3].iter().all(|&channel| channel < 64),
        png::ColorType::Rgba => {
            pixel[..3].iter().all(|&channel| channel < 64) && pixel[3] >= 128
        }
        png::ColorType::Indexed => false, // EXPAND should have removed indexed color.
    }
}

impl Font {
    /// Import a fixed-cell PNG sprite sheet directly into a packed GBF font.
    ///
    /// This does not store PNG pixels or guide colors in the output: each
    /// glyph pixel becomes a single bit in the GBF bitmap.
    pub fn from_png(input: &[u8], options: PngFontOptions) -> Result<Self, FontError> {
        let header = FontHeader {
            width: options.width,
            height: options.height,
            first: options.first,
            last: options.last,
            fallback: options.fallback,
        };
        header.encode()?;

        let mut decoder = png::Decoder::new(Cursor::new(input));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().map_err(|_| FontError::InvalidPng)?;

        // Bound memory use for malformed or unreasonably large input assets.
        let info = reader.info();
        if info.width == 0 || info.height == 0 || info.width > 2048 || info.height > 2048 {
            return Err(FontError::InvalidPng);
        }

        let buffer_size = reader.output_buffer_size().ok_or(FontError::InvalidPng)?;
        let mut buffer = vec![0u8; buffer_size];
        let frame = reader.next_frame(&mut buffer).map_err(|_| FontError::InvalidPng)?;
        let channels = match frame.color_type {
            png::ColorType::Grayscale => 1,
            png::ColorType::GrayscaleAlpha => 2,
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            png::ColorType::Indexed => return Err(FontError::InvalidPng),
        };
        let image_width = frame.width as usize;
        let image_height = frame.height as usize;
        if frame.buffer_size() != image_width * image_height * channels {
            return Err(FontError::InvalidPng);
        }
        let image = &buffer[..frame.buffer_size()];

        let cell_width = u32::from(options.width);
        let cell_height = u32::from(options.height);
        let gap = u32::from(options.margin);
        let stride_x = cell_width + gap;
        let stride_y = cell_height + gap;
        let available_width = frame.width.checked_sub(options.origin_x)
            .ok_or(FontError::InvalidPng)?;
        let available_height = frame.height.checked_sub(options.origin_y)
            .ok_or(FontError::InvalidPng)?;
        // Include a trailing virtual margin when counting complete cells.
        let columns = (available_width + gap) / stride_x;
        let rows = (available_height + gap) / stride_y;
        if columns == 0 || rows == 0 || u64::from(columns) * u64::from(rows) < header.glyph_count() as u64 {
            return Err(FontError::InvalidPng);
        }

        let glyph_pixels = usize::from(options.width) * usize::from(options.height);
        let mut pixels = Vec::with_capacity(header.glyph_count() * glyph_pixels);
        for glyph in 0..header.glyph_count() {
            let x0 = options.origin_x + (glyph as u32 % columns) * stride_x;
            let y0 = options.origin_y + (glyph as u32 / columns) * stride_y;
            for y in y0..y0 + cell_height {
                for x in x0..x0 + cell_width {
                    let offset = ((y as usize) * image_width + x as usize) * channels;
                    pixels.push(is_ink(&image[offset..offset + channels], frame.color_type));
                }
            }
        }
        Font::new(header, bitmap::pack(&pixels))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(width: u8, height: u8, first: u8, last: u8) -> PngFontOptions {
        PngFontOptions {
            width,
            height,
            margin: 0,
            origin_x: 0,
            origin_y: 0,
            first,
            last,
            fallback: 0,
        }
    }

    fn encode_png(width: u32, height: u32, color: png::ColorType, data: &[u8]) -> Vec<u8> {
        let mut result = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut result, width, height);
            encoder.set_color(color);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(data).unwrap();
        }
        result
    }

    fn set_rgba(image: &mut [u8], width: usize, x: usize, y: usize, value: [u8; 4]) {
        let offset = (y * width + x) * 4;
        image[offset..offset + 4].copy_from_slice(&value);
    }

    #[test]
    fn imports_two_glyphs_without_padding() {
        // Two 3x3 cells with a red guide column between them.
        let mut rgba = vec![255u8; 7 * 3 * 4];
        for y in 0..3 {
            set_rgba(&mut rgba, 7, 3, y, [255, 0, 0, 255]);
        }
        let first = [[1, 0, 1], [0, 1, 0], [1, 0, 1]];
        let second = [[1, 1, 1], [1, 0, 0], [1, 1, 1]];
        for y in 0..3 {
            for x in 0..3 {
                if first[y][x] == 1 {
                    set_rgba(&mut rgba, 7, x, y, [0, 0, 0, 255]);
                }
                if second[y][x] == 1 {
                    set_rgba(&mut rgba, 7, x + 4, y, [0, 0, 0, 255]);
                }
            }
        }
        let image = encode_png(7, 3, png::ColorType::Rgba, &rgba);
        let mut layout = options(3, 3, 65, 66);
        layout.margin = 1;
        let font = Font::from_png(&image, layout).unwrap();
        assert_eq!(font.bitmap, vec![0xAA, 0xF9, 0xC0]);
        assert_eq!(font.to_gbf().unwrap().len(), 13);
        assert_eq!((font.header.first, font.header.last), (65, 66));
    }

    #[test]
    fn ignores_color_guides_and_transparency() {
        let rgba = [
            0, 0, 0, 255,       255, 0, 0, 255,
            160, 0, 255, 255,   0, 0, 0, 0,
        ];
        let image = encode_png(2, 2, png::ColorType::Rgba, &rgba);
        let font = Font::from_png(&image, options(2, 2, 65, 65)).unwrap();
        assert_eq!(font.bitmap, vec![0x80]);
    }

    #[test]
    fn supports_origin_offsets_and_outer_borders() {
        let mut rgba = vec![255u8; 5 * 5 * 4];
        set_rgba(&mut rgba, 5, 1, 1, [0, 0, 0, 255]);
        set_rgba(&mut rgba, 5, 3, 3, [0, 0, 0, 255]);
        let image = encode_png(5, 5, png::ColorType::Rgba, &rgba);
        let mut layout = options(3, 3, 63, 63);
        layout.origin_x = 1;
        layout.origin_y = 1;
        let font = Font::from_png(&image, layout).unwrap();
        assert_eq!(font.bitmap, vec![0x80, 0x80]);
    }

    #[test]
    fn reads_multiple_rows_of_glyphs() {
        let mut rgba = vec![255u8; 3 * 7 * 4];
        set_rgba(&mut rgba, 3, 0, 0, [0, 0, 0, 255]);
        set_rgba(&mut rgba, 3, 2, 6, [0, 0, 0, 255]);
        let image = encode_png(3, 7, png::ColorType::Rgba, &rgba);
        let mut layout = options(3, 3, 65, 66);
        layout.margin = 1;
        let font = Font::from_png(&image, layout).unwrap();
        assert_eq!(font.bitmap.len(), 3); // 18 bits total.
        assert!(bitmap::get_pixel(&font.bitmap, 0));
        assert!(bitmap::get_pixel(&font.bitmap, 17));
        assert!(!bitmap::get_pixel(&font.bitmap, 9));
    }

    #[test]
    fn supports_rgb_without_alpha() {
        let rgb = [0, 0, 0, 255, 255, 255];
        let image = encode_png(2, 1, png::ColorType::Rgb, &rgb);
        let font = Font::from_png(&image, options(2, 1, 65, 65)).unwrap();
        assert_eq!(font.bitmap, vec![0x80]);
    }

    #[test]
    fn supports_palette_pngs() {
        let mut output = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut output, 2, 1);
            encoder.set_color(png::ColorType::Indexed);
            encoder.set_depth(png::BitDepth::Eight);
            // Black foreground, red guide/background.
            encoder.set_palette(vec![0, 0, 0, 255, 0, 0]);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&[0, 1]).unwrap();
        }
        let font = Font::from_png(&output, options(2, 1, 65, 65)).unwrap();
        assert_eq!(font.bitmap, vec![0x80]);
    }

    #[test]
    fn rejects_invalid_png_and_insufficient_cells() {
        assert!(matches!(
            Font::from_png(b"not a PNG", options(3, 3, 65, 65)),
            Err(FontError::InvalidPng)
        ));
        let image = encode_png(3, 3, png::ColorType::Rgba, &[255; 36]);
        assert!(matches!(
            Font::from_png(&image, options(3, 3, 65, 66)),
            Err(FontError::InvalidPng)
        ));
    }

    #[test]
    fn rejects_out_of_bounds_origin() {
        let image = encode_png(3, 3, png::ColorType::Rgba, &[255; 36]);
        let mut layout = options(3, 3, 65, 65);
        layout.origin_x = 4;
        assert!(matches!(Font::from_png(&image, layout), Err(FontError::InvalidPng)));
    }

    #[test]
    fn rejects_bad_font_metadata() {
        let image = encode_png(3, 3, png::ColorType::Rgba, &[255; 36]);
        let mut layout = options(3, 3, 65, 65);
        layout.width = 0;
        assert!(matches!(Font::from_png(&image, layout), Err(FontError::InvalidDimensions)));
        layout.width = 3;
        layout.fallback = 1;
        assert!(matches!(Font::from_png(&image, layout), Err(FontError::InvalidFallback)));
    }
}

use crate::conv::bitmap;
use crate::conv::error::FontError;
use crate::conv::font::Font;
use crate::conv::header::FontHeader;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Bounds {
    width: u8,
    height: u8,
    x_offset: i32,
    y_offset: i32,
}

fn bounds<'a>(mut fields: impl Iterator<Item = &'a str>) -> Result<Bounds, FontError> {
    let width = fields.next().ok_or(FontError::InvalidBdf)?
        .parse().map_err(|_| FontError::InvalidBdf)?;
    let height = fields.next().ok_or(FontError::InvalidBdf)?
        .parse().map_err(|_| FontError::InvalidBdf)?;
    let x_offset = fields.next().ok_or(FontError::InvalidBdf)?
        .parse().map_err(|_| FontError::InvalidBdf)?;
    let y_offset = fields.next().ok_or(FontError::InvalidBdf)?
        .parse().map_err(|_| FontError::InvalidBdf)?;
    if fields.next().is_some() {
        return Err(FontError::InvalidBdf);
    }
    Ok(Bounds { width, height, x_offset, y_offset })
}

/// Read one BDF character block. Ignore glyphs outside the requested range.
fn read_glyph<'a>(
    lines: &mut impl Iterator<Item = &'a str>,
    cell: Bounds,
    first: u8,
    last: u8,
) -> Result<Option<(u8, Vec<bool>)>, FontError> {
    let mut encoding = None;
    let mut geometry = None;
    let mut advance = None;
    let mut rows = Vec::new();
    let mut in_bitmap = false;

    loop {
        let line = lines.next().ok_or(FontError::InvalidBdf)?;
        if line == "ENDCHAR" {
            break;
        }
        if in_bitmap {
            rows.push(line);
            continue;
        }
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("ENCODING") => {
                if encoding.is_some() {
                    return Err(FontError::InvalidBdf);
                }
                encoding = Some(fields.next().ok_or(FontError::InvalidBdf)?
                    .parse::<i32>().map_err(|_| FontError::InvalidBdf)?);
            }
            Some("DWIDTH") => {
                if advance.is_some() {
                    return Err(FontError::InvalidBdf);
                }
                let x = fields.next().ok_or(FontError::InvalidBdf)?
                    .parse::<i32>().map_err(|_| FontError::InvalidBdf)?;
                let y = fields.next().ok_or(FontError::InvalidBdf)?
                    .parse::<i32>().map_err(|_| FontError::InvalidBdf)?;
                advance = Some((x, y));
            }
            Some("BBX") => {
                if geometry.is_some() {
                    return Err(FontError::InvalidBdf);
                }
                geometry = Some(bounds(fields)?);
            }
            Some("BITMAP") => in_bitmap = true,
            _ => {}
        }
    }

    let encoding = encoding.ok_or(FontError::InvalidBdf)?;
    let geometry = geometry.ok_or(FontError::InvalidBdf)?;
    if !in_bitmap {
        return Err(FontError::InvalidBdf);
    }
    if encoding < i32::from(first) || encoding > i32::from(last) {
        return Ok(None);
    }
    // GBF v1 has fixed cells, so no per-glyph offsets or advances.
    if geometry != cell || advance != Some((i32::from(cell.width), 0))
        || rows.len() != usize::from(cell.height)
    {
        return Err(FontError::InvalidBdf);
    }

    let width = usize::from(cell.width);
    let mut pixels = Vec::with_capacity(width * usize::from(cell.height));
    let bytes_per_row = width.div_ceil(8);
    for row in rows {
        // BDF pads each hexadecimal row to a whole byte; GBF does not.
        if row.len() != bytes_per_row * 2 {
            return Err(FontError::InvalidBdf);
        }
        let bytes = row.as_bytes().chunks_exact(2)
            .map(|pair| {
                let hex = std::str::from_utf8(pair).map_err(|_| FontError::InvalidBdf)?;
                u8::from_str_radix(hex, 16).map_err(|_| FontError::InvalidBdf)
            })
            .collect::<Result<Vec<_>, _>>()?;
        for x in 0..width {
            pixels.push(bytes[x / 8] & (0x80 >> (x % 8)) != 0);
        }
    }
    Ok(Some((encoding as u8, pixels)))
}

impl Font {
    /// Import a fixed-cell BDF fonts into our packed GBF representation.
    /// `fallback` is an index within the inclusive `first..=last` range.
    /// Missing characters in that range are replaced by the fallback glyph.
    pub fn from_bdf(input: &str, first: u8, last: u8, fallback: u8)
        -> Result<Self, FontError>
    {
        if first > last {
            return Err(FontError::InvalidRange);
        }
        let count = usize::from(last) - usize::from(first) + 1;
        if usize::from(fallback) >= count {
            return Err(FontError::InvalidFallback);
        }

        let mut lines = input.lines().map(str::trim).filter(|line| !line.is_empty());
        if !lines.next().is_some_and(|line| line.starts_with("STARTFONT ")) {
            return Err(FontError::InvalidBdf);
        }

        let mut cell = None;
        let mut glyphs: Vec<Option<Vec<bool>>> = vec![None; count];
        let mut ended = false;
        while let Some(line) = lines.next() {
            if line == "ENDFONT" {
                ended = true;
                break;
            }
            if let Some(rest) = line.strip_prefix("FONTBOUNDINGBOX ") {
                if cell.is_some() {
                    return Err(FontError::InvalidBdf);
                }
                let box_ = bounds(rest.split_whitespace())?;
                if box_.width == 0 || box_.height == 0 {
                    return Err(FontError::InvalidDimensions);
                }
                cell = Some(box_);
            } else if line.starts_with("STARTCHAR ") {
                let geometry = cell.ok_or(FontError::InvalidBdf)?;
                if let Some((code, pixels)) = read_glyph(&mut lines, geometry, first, last)? {
                    let slot = &mut glyphs[usize::from(code - first)];
                    if slot.is_some() {
                        return Err(FontError::InvalidBdf);
                    }
                    *slot = Some(pixels);
                }
            }
        }
        let cell = cell.ok_or(FontError::InvalidBdf)?;
        if !ended {
            return Err(FontError::InvalidBdf);
        }
        let backup = glyphs[usize::from(fallback)]
            .as_ref().ok_or(FontError::MissingGlyph)?.clone();
        let mut pixels = Vec::with_capacity(
            count * usize::from(cell.width) * usize::from(cell.height),
        );
        for glyph in &glyphs {
            pixels.extend_from_slice(glyph.as_deref().unwrap_or(&backup));
        }
        let header = FontHeader {
            width: cell.width,
            height: cell.height,
            first,
            last,
            fallback,
        };
        Font::new(header, bitmap::pack(&pixels))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> &'static str {
        "STARTFONT 2.1\n\
         FONTBOUNDINGBOX 3 3 0 0\n\
         CHARS 2\n\
         STARTCHAR A\n\
         ENCODING 65\n\
         DWIDTH 3 0\n\
         BBX 3 3 0 0\n\
         BITMAP\n\
         A0\n\
         40\n\
         A0\n\
         ENDCHAR\n\
         STARTCHAR QUESTION\n\
         ENCODING 63\n\
         DWIDTH 3 0\n\
         BBX 3 3 0 0\n\
         BITMAP\n\
         E0\n\
         20\n\
         40\n\
         ENDCHAR\n\
         ENDFONT\n"
    }

    #[test]
    fn imports_out_of_order_glyphs_and_replaces_missing() {
        let font = Font::from_bdf(sample(), 63, 65, 0).unwrap();
        assert_eq!((font.header.width, font.header.height), (3, 3));
        assert_eq!((font.header.first, font.header.last, font.header.fallback), (63, 65, 0));
        assert_eq!(font.bitmap.len(), 4); // 3 glyphs * 9 bits = 27 bits.
        for offset in 0..9 {
            assert_eq!(bitmap::get_pixel(&font.bitmap, offset),
                       bitmap::get_pixel(&font.bitmap, 9 + offset));
        }
        assert_eq!(font.to_gbf().unwrap().len(), 14);
    }

    #[test]
    fn bdf_rows_are_msb_first_and_have_no_row_padding_in_gbf() {
        let font = Font::from_bdf(sample(), 65, 65, 0).unwrap();
        let expected = [true, false, true, false, true, false, true, false, true];
        for (i, &pixel) in expected.iter().enumerate() {
            assert_eq!(bitmap::get_pixel(&font.bitmap, i), pixel);
        }
        assert_eq!(font.bitmap, vec![0xAA, 0x80]);
    }

    #[test]
    fn supports_rows_wider_than_eight_pixels() {
        let bdf = "STARTFONT 2.1\nFONTBOUNDINGBOX 10 2 0 0\n\
                   STARTCHAR A\nENCODING 65\nDWIDTH 10 0\nBBX 10 2 0 0\nBITMAP\nFFC0\n8040\nENDCHAR\nENDFONT\n";
        let font = Font::from_bdf(bdf, 65, 65, 0).unwrap();
        assert_eq!(font.bitmap.len(), 3); // 20 bits, not 4 row-padded bytes.
        assert_eq!(font.bitmap, vec![0xFF, 0xE0, 0x10]);
    }

    #[test]
    fn rejects_bad_hex_and_missing_rows() {
        for broken in [sample().replace("E0", "XX"), sample().replace("E0\n20\n40", "E0\n20")] {
            assert!(matches!(Font::from_bdf(&broken, 63, 65, 0), Err(FontError::InvalidBdf)));
        }
    }

    #[test]
    fn rejects_nonmatching_glyph_geometry() {
        let input = sample().replace("BBX 3 3 0 0", "BBX 3 3 1 0");
        assert!(matches!(Font::from_bdf(&input, 63, 65, 0), Err(FontError::InvalidBdf)));
    }

    #[test]
    fn rejects_variable_character_advance() {
        let input = sample().replace("DWIDTH 3 0", "DWIDTH 2 0");
        assert!(matches!(Font::from_bdf(&input, 63, 65, 0), Err(FontError::InvalidBdf)));
    }

    #[test]
    fn ignores_unicode_glyphs_outside_selected_range() {
        let extra = "STARTCHAR OTHER\nENCODING 9472\nDWIDTH 3 0\nBBX 3 3 0 0\n\
                     BITMAP\nE0\nE0\nE0\nENDCHAR\nENDFONT";
        let input = sample().replace("ENDFONT", extra);
        assert!(Font::from_bdf(&input, 65, 65, 0).is_ok());
    }

    #[test]
    fn reports_missing_fallback_glyph() {
        assert!(matches!(Font::from_bdf(sample(), 64, 65, 0), Err(FontError::MissingGlyph)));
    }

    #[test]
    fn rejects_invalid_requested_ranges() {
        assert!(matches!(Font::from_bdf(sample(), 66, 65, 0), Err(FontError::InvalidRange)));
        assert!(matches!(Font::from_bdf(sample(), 63, 65, 3), Err(FontError::InvalidFallback)));
    }

    #[test]
    fn detects_missing_or_truncated_bdf() {
        assert!(matches!(Font::from_bdf("", 65, 65, 0), Err(FontError::InvalidBdf)));
        let input = sample().replace("ENDFONT", "");
        assert!(matches!(Font::from_bdf(&input, 65, 65, 0), Err(FontError::InvalidBdf)));
        let input = sample().replace("ENDCHAR", "");
        assert!(matches!(Font::from_bdf(&input, 65, 65, 0), Err(FontError::InvalidBdf)));
    }
}

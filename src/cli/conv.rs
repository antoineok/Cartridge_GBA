//! `cartridge conv`: host-side fonts conversion CLI subcommand.
//! Dispatched by `cli::run`, alongside build, emu, and header.

use std::ffi::OsString;
use std::fs;
use std::process::ExitCode;
use std::path::{Path, PathBuf};

use crate::conv::font::Font;
use crate::conv::png::PngFontOptions;

pub const HELP: &str = "\
Usage: cartridge conv <FONT.bdf|FONT.png> -o <FONT.bin> [OPTIONS]\n\
\n\
Options:\n\
  -o, --output PATH    Output packed GBF binary (required)\n\
      --header PATH    Also write a C header with GBF layout and fonts metadata\n\
      --first N        First character code (default: 32)\n\
      --last N         Last character code, inclusive (default: 126)\n\
      --fallback N     Fallback GLYPH INDEX, not character code (default: 31)\n\
  -w, --width N        PNG glyph cell width (required for PNG)\n\
      --height N       PNG glyph cell height (required for PNG)\n\
  -p, --margin N       PNG gap between glyph cells (default: 0)\n\
      --origin-x N     PNG first-cell X coordinate (default: 0)\n\
      --origin-y N     PNG first-cell Y coordinate (default: 0)\n\
  -h, --help           Show this help\n\
\n\
Numbers may be decimal or hexadecimal (0x prefix).\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConvOptions {
    pub input: PathBuf,
    pub output: PathBuf,
    pub header: Option<PathBuf>,
    pub first: u8,
    pub last: u8,
    pub fallback: u8,
    pub width: Option<u8>,
    pub height: Option<u8>,
    pub margin: u8,
    pub origin_x: u32,
    pub origin_y: u32,
}

fn integer(value: &str) -> Result<u32, String> {
    if let Some(hex) = value.strip_prefix("0x").or_else(|| value.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).map_err(|_| format!("invalid number: {value}"))
    } else {
        value.parse::<u32>().map_err(|_| format!("invalid number: {value}"))
    }
}

fn byte(value: &str) -> Result<u8, String> {
    u8::try_from(integer(value)?).map_err(|_| format!("number exceeds 255: {value}"))
}

impl ConvOptions {
    /// `None` means `--help` was requested.
    pub fn parse(args: &[String]) -> Result<Option<Self>, String> {
        let mut input = None;
        let mut output = None;
        let mut header = None;
        let (mut first, mut last, mut fallback) = (32, 126, 31);
        let (mut width, mut height) = (None, None);
        let (mut margin, mut origin_x, mut origin_y) = (0, 0, 0);

        let mut index = 0;
        while index < args.len() {
            let flag = args[index].as_str();
            if flag == "--help" || flag == "-h" {
                return Ok(None);
            }
            if !flag.starts_with('-') {
                if input.replace(PathBuf::from(flag)).is_some() {
                    return Err("expected one input fonts file".into());
                }
                index += 1;
                continue;
            }
            index += 1;
            let value = args.get(index)
                .ok_or_else(|| format!("missing value for {flag}"))?;
            match flag {
                "-o" | "--output" => output = Some(PathBuf::from(value.as_str())),
                "--header" => header = Some(PathBuf::from(value.as_str())),
                "--first" => first = byte(value)?,
                "--last" => last = byte(value)?,
                "--fallback" => fallback = byte(value)?,
                "-w" | "--width" => width = Some(byte(value)?),
                "--height" => height = Some(byte(value)?),
                "-p" | "--margin" => margin = byte(value)?,
                "--origin-x" => origin_x = integer(value)?,
                "--origin-y" => origin_y = integer(value)?,
                _ => return Err(format!("unknown option: {flag}")),
            }
            index += 1;
        }
        Ok(Some(Self {
            input: input.ok_or("missing input fonts file")?,
            output: output.ok_or("missing --output PATH")?,
            header, first, last, fallback, width, height, margin, origin_x, origin_y,
        }))
    }
}

/// Resolve existing files and prospective output paths to comparable names.
/// Prevent accidental overwrites of an input fonts or the other output.
fn target_path(path: &Path) -> Result<PathBuf, String> {
    if path.exists() {
        return fs::canonicalize(path)
            .map_err(|e| format!("{}: {e}", path.display()));
    }
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = fs::canonicalize(parent)
        .map_err(|e| format!("{}: {e}", parent.display()))?;
    let filename = path.file_name().ok_or("invalid output path")?;
    Ok(parent.join(filename))
}

fn load_font(options: &ConvOptions) -> Result<Font, String> {
    let extension = options.input.extension().and_then(|ext| ext.to_str())
        .unwrap_or("").to_ascii_lowercase();
    match extension.as_str() {
        "bdf" => {
            if options.width.is_some() || options.height.is_some()
                || options.margin != 0 || options.origin_x != 0 || options.origin_y != 0
            {
                return Err("PNG geometry options cannot be used with a BDF fonts".into());
            }
            let contents = fs::read_to_string(&options.input)
                .map_err(|e| format!("{}: {e}", options.input.display()))?;
            Font::from_bdf(&contents, options.first, options.last, options.fallback)
                .map_err(|e| format!("BDF import failed: {e:?}"))
        }
        "png" => {
            let width = options.width.ok_or("PNG requires --width")?;
            let height = options.height.ok_or("PNG requires --height")?;
            let contents = fs::read(&options.input)
                .map_err(|e| format!("{}: {e}", options.input.display()))?;
            Font::from_png(&contents, PngFontOptions {
                width, height,
                margin: options.margin,
                origin_x: options.origin_x,
                origin_y: options.origin_y,
                first: options.first,
                last: options.last,
                fallback: options.fallback,
            }).map_err(|e| format!("PNG import failed: {e:?}"))
        }
        _ => Err("fonts input must be a .bdf or .png file".into()),
    }
}

fn c_identifier(stem: &str) -> String {
    let mut name = String::new();
    for (i, ch) in stem.chars().enumerate() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            if i == 0 && ch.is_ascii_digit() {
                name.push('_');
            }
            name.push(ch.to_ascii_uppercase());
        } else {
            name.push('_');
        }
    }
    if name.is_empty() { name.push_str("FONT"); }
    name
}

/// Metadata-only header. The .bin remains the source of pixel data and must
/// be embedded/linked separately by a C project (e.g. assembler .incbin).
fn c_header(font: &Font, output: &Path) -> String {
    let stem = output.file_stem().and_then(|s| s.to_str()).unwrap_or("fonts");
    let symbol = c_identifier(stem);
    let prefix = format!("CARTRIDGE_{symbol}_GBF");
    let h = &font.header;
    format!("\
/* Generated by cartridge conv. Metadata only; link the .bin separately. */\n\
#ifndef {prefix}_H\n\
#define {prefix}_H\n\
\n\
#include <stdint.h>\n\
\n\
#ifndef CARTRIDGE_GBF_V1_LAYOUT\n\
#define CARTRIDGE_GBF_V1_LAYOUT\n\
/* Every field occupies one byte: 10 bytes total. */\n\
typedef struct {{\n\
    uint8_t magic[4];\n\
    uint8_t version;\n\
    uint8_t width;\n\
    uint8_t height;\n\
    uint8_t first;\n\
    uint8_t last;\n\
    uint8_t fallback;\n\
}} gbf_header_v1;\n\
#endif\n\
\n\
#define {prefix}_HEADER_SIZE 10u\n\
#define {prefix}_WIDTH {width}u\n\
#define {prefix}_HEIGHT {height}u\n\
#define {prefix}_FIRST {first}u\n\
#define {prefix}_LAST {last}u\n\
#define {prefix}_FALLBACK_INDEX {fallback}u\n\
#define {prefix}_BITMAP_SIZE {bitmap_len}u\n\
#define {prefix}_FILE_SIZE {file_len}u\n\
\n\
#endif /* {prefix}_H */\n",
        width = h.width,
        height = h.height,
        first = h.first,
        last = h.last,
        fallback = h.fallback,
        bitmap_len = font.bitmap.len(),
        file_len = 10 + font.bitmap.len(),
    )
}

fn convert(options: &ConvOptions) -> Result<(), String> {
    let source_path = target_path(&options.input)?;
    let output_path = target_path(&options.output)?;
    if source_path == output_path {
        return Err("output must not overwrite the source fonts".into());
    }
    if let Some(path) = &options.header {
        let header_path = target_path(path)?;
        if header_path == source_path || header_path == output_path {
            return Err("--header must use a distinct path".into());
        }
    }

    let font = load_font(options)?;
    let bytes = font.to_gbf().map_err(|e| format!("GBF serialization failed: {e:?}"))?;
    let header = options.header.as_ref().map(|_| c_header(&font, &options.output));
    fs::write(&options.output, &bytes)
        .map_err(|e| format!("{}: {e}", options.output.display()))?;
    if let (Some(path), Some(content)) = (&options.header, header) {
        fs::write(path, content)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// Performs conversion after parsing; kept separate for unit tests.
#[cfg(test)]
fn execute(args: &[String]) -> Result<(), String> {
    match ConvOptions::parse(args)? {
        Some(options) => convert(&options),
        None => Ok(()),
    }
}

/// Invoked by the parent CLI router with all arguments following `conv`.
pub(super) fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let args: Result<Vec<String>, _> = args.into_iter()
        .map(|arg| arg.into_string().map_err(|_| "argument must be valid UTF-8"))
        .collect();
    let args = match args {
        Ok(args) => args,
        Err(error) => return super::fail(HELP, error),
    };

    match ConvOptions::parse(&args) {
        Ok(None) => super::help(HELP),
        Ok(Some(options)) => match convert(&options) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => super::fail(HELP, &error),
        },
        Err(error) => super::fail(HELP, &error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            let seq = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir()
                .join(format!("cartridge-conv-test-{}-{seq}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn path(&self, file: &str) -> PathBuf { self.0.join(file) }
    }
    impl Drop for TempDir {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    const BDF: &str = "STARTFONT 2.1\nFONTBOUNDINGBOX 3 3 0 0\n\
        STARTCHAR QUESTION\nENCODING 63\nDWIDTH 3 0\nBBX 3 3 0 0\n\
        BITMAP\nE0\n20\n40\nENDCHAR\n\
        STARTCHAR A\nENCODING 65\nDWIDTH 3 0\nBBX 3 3 0 0\n\
        BITMAP\nA0\n40\nA0\nENDCHAR\nENDFONT\n";

    #[test]
    fn parses_options_and_hex() {
        let opts = ConvOptions::parse(&args(&[
            "spleen.bdf", "-o", "spleen.bin", "--header", "spleen.h",
            "--first", "0x20", "--last", "0x7e", "--fallback", "31",
        ])).unwrap().unwrap();
        assert_eq!((opts.first, opts.last, opts.fallback), (32, 126, 31));
        assert_eq!(opts.header, Some(PathBuf::from("spleen.h")));
        assert_eq!(opts.width, None);
    }

    #[test]
    fn rejects_missing_or_unknown_options() {
        for argv in [
            vec!["fonts.bdf", "-o"],
            vec!["fonts.bdf"],
            vec!["fonts.bdf", "-o", "out.bin", "--bogus", "x"],
            vec!["fonts.bdf", "-o", "out.bin", "--first", "256"],
            vec!["a.bdf", "b.bdf", "-o", "out.bin"],
        ] {
            assert!(ConvOptions::parse(&args(&argv)).is_err(), "{argv:?}");
        }
        assert!(ConvOptions::parse(&args(&["--help"])).unwrap().is_none());
    }

    #[test]
    fn c_header_contains_metadata_not_bitmap() {
        let font = Font::from_bdf(BDF, 63, 65, 0).unwrap();
        let text = c_header(&font, Path::new("spleen-6x12.bin"));
        assert!(text.contains("CARTRIDGE_SPLEEN_6X12_GBF_WIDTH 3u"));
        assert!(text.contains("CARTRIDGE_SPLEEN_6X12_GBF_FILE_SIZE 14u"));
        assert!(text.contains("gbf_header_v1"));
        assert!(!text.contains("0xAA"));
    }

    #[test]
    fn converts_bdf_and_writes_optional_header() {
        let dir = TempDir::new();
        let input = dir.path("fonts.bdf");
        let output = dir.path("fonts.bin");
        let header = dir.path("fonts.h");
        fs::write(&input, BDF).unwrap();
        let argv = vec![
            input.display().to_string(), "-o".into(), output.display().to_string(),
            "--header".into(), header.display().to_string(),
            "--first".into(), "63".into(), "--last".into(), "65".into(),
            "--fallback".into(), "0".into(),
        ];
        execute(&argv).unwrap();
        let bytes = fs::read(output).unwrap();
        assert_eq!(&bytes[..10], &[b'G', b'B', b'F', 0, 1, 3, 3, 63, 65, 0]);
        assert_eq!(bytes.len(), 14); // 3 glyphs * 9 bits = 27 bits.
        assert!(fs::read_to_string(header).unwrap().contains("_FILE_SIZE 14u"));
    }

    #[test]
    fn rejects_input_output_collision() {
        let dir = TempDir::new();
        let input = dir.path("fonts.bdf");
        fs::write(&input, BDF).unwrap();
        let argv = vec![input.display().to_string(), "-o".into(), input.display().to_string()];
        assert!(execute(&argv).is_err());
        assert_eq!(fs::read_to_string(input).unwrap(), BDF);
    }

    #[test]
    fn png_requires_dimensions() {
        let dir = TempDir::new();
        let input = dir.path("fonts.png");
        fs::write(&input, b"not a PNG").unwrap();
        let argv = vec![input.display().to_string(), "-o".into(), dir.path("x.bin").display().to_string()];
        assert!(execute(&argv).unwrap_err().contains("--width"));
    }

    #[test]
    fn cli_entry_matches_parent_dispatcher() {
        assert_eq!(run([OsString::from("--help")]), ExitCode::SUCCESS);
        assert_eq!(run([OsString::from("--unknown")]), ExitCode::from(2));
        assert_eq!(run([OsString::from("fonts.bdf")]), ExitCode::from(2));
    }
}

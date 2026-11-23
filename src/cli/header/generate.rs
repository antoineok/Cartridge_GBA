use crate::cartridge::header::CartridgeHeader;
use crate::cartridge::header::consts::{
    DEFAULT_DEVICE_TYPE, DEFAULT_ENTRY_POINT, DEFAULT_GAME_CODE, DEFAULT_MAKER_CODE,
    DEFAULT_SOFTWARE_VERSION, HEADER_SIZE,
};
use crate::cli::{fail, help};
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

const GEN_HELP: &str = "\
Usage: cartridge hdr gen [OPTIONS]

Options:
  -b, --binary FILE      Input binary file [required]
  -o, --output FILE      Output ROM filename [required]
  -n, --name TEXT        Internal cartridge name, max 12 chars
                         (default: output filename, truncated to 12)
  -e, --entrypoint N     Entry point address, decimal or 0x hex (default: 0xC0)
      --game-code TEXT   4-character game code (default: ABCE)
      --maker-code TEXT  2-character maker code (default: 00)
      --version N        Software version, 0-255 (default: 0)
  -h, --help             Show this message and exit";

struct GenOpts {
    binary: PathBuf,
    output: PathBuf,
    name: Option<[u8; 12]>,
    entry_point: Option<u32>,
    game_code: Option<[u8; 4]>,
    maker_code: Option<[u8; 2]>,
    version: Option<u8>,
}

/// Ok(None) means --help was requested.
fn parse_gen(args: impl IntoIterator<Item = OsString>) -> Result<Option<GenOpts>, String> {
    let mut it = args.into_iter();
    let (mut binary, mut output) = (None, None);
    let (mut name, mut entry_point) = (None, None);
    let (mut game_code, mut maker_code, mut version) = (None, None, None);

    while let Some(arg) = it.next() {
        let flag = arg.to_str().ok_or("unexpected non-UTF-8 argument")?;
        match flag {
            "-h" | "--help" => return Ok(None),
            "-b" | "--binary" => binary = Some(PathBuf::from(value(flag, &mut it)?)),
            "-o" | "--output" => output = Some(PathBuf::from(value(flag, &mut it)?)),
            "-n" | "--name" => name = Some(padded_ascii::<12>(flag, &text(flag, &mut it)?)?),
            "-e" | "--entrypoint" => entry_point = Some(parse_u32(flag, &text(flag, &mut it)?)?),
            "--game-code" => game_code = Some(fixed_ascii::<4>(flag, &text(flag, &mut it)?)?),
            "--maker-code" => maker_code = Some(fixed_ascii::<2>(flag, &text(flag, &mut it)?)?),
            "--version" => {
                version = Some(
                    text(flag, &mut it)?
                        .parse::<u8>()
                        .map_err(|_| format!("{flag}: expected a number from 0 to 255"))?,
                )
            }
            _ => return Err(format!("unknown option: {flag}")),
        }
    }

    Ok(Some(GenOpts {
        binary: binary.ok_or("--binary is required")?,
        output: output.ok_or("--output is required")?,
        name,
        entry_point,
        game_code,
        maker_code,
        version,
    }))
}

fn value(flag: &str, it: &mut impl Iterator<Item = OsString>) -> Result<OsString, String> {
    it.next().ok_or_else(|| format!("{flag}: missing value"))
}

fn text(flag: &str, it: &mut impl Iterator<Item = OsString>) -> Result<String, String> {
    value(flag, it)?
        .into_string()
        .map_err(|_| format!("{flag}: value must be valid UTF-8"))
}

/// Accepts decimal or `0x` hex, with optional `_` separators (e.g. 0x0000_00C0).
fn parse_u32(flag: &str, s: &str) -> Result<u32, String> {
    let clean = s.replace('_', "");
    let parsed = match clean
        .strip_prefix("0x")
        .or_else(|| clean.strip_prefix("0X"))
    {
        Some(hex) => u32::from_str_radix(hex, 16),
        None => clean.parse::<u32>(),
    };
    parsed.map_err(|_| format!("{flag}: expected a 32-bit number (decimal or 0x hex)"))
}

fn fixed_ascii<const N: usize>(flag: &str, s: &str) -> Result<[u8; N], String> {
    if !s.is_ascii() || s.len() != N {
        return Err(format!("{flag}: expected exactly {N} ASCII characters"));
    }
    let mut out = [0u8; N];
    out.copy_from_slice(s.as_bytes());
    Ok(out)
}

fn padded_ascii<const N: usize>(flag: &str, s: &str) -> Result<[u8; N], String> {
    if !s.is_ascii() || s.len() > N {
        return Err(format!("{flag}: expected at most {N} ASCII characters"));
    }
    let mut out = [0u8; N];
    out[..s.len()].copy_from_slice(s.as_bytes());
    Ok(out)
}

/// Default cartridge name: the output file stem, truncated to N bytes.
/// Errors if the stem isn't ASCII rather than silently dropping characters.
fn name_from_path<const N: usize>(path: &Path) -> Result<[u8; N], String> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "output filename is not valid UTF-8; pass --name".to_string())?;
    if !stem.is_ascii() {
        return Err(format!(
            "output filename {stem:?} is not ASCII; pass --name"
        ));
    }
    let mut out = [0u8; N];
    let n = stem.len().min(N);
    out[..n].copy_from_slice(&stem.as_bytes()[..n]);
    Ok(out)
}

pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    match parse_gen(args) {
        Ok(None) => help(GEN_HELP),
        Ok(Some(opts)) => generate(&opts),
        Err(e) => fail(GEN_HELP, &e),
    }
}

fn generate(opts: &GenOpts) -> ExitCode {
    let name = match opts.name {
        Some(n) => n,
        None => match name_from_path::<12>(&opts.output) {
            Ok(n) => n,
            Err(e) => return fail(GEN_HELP, &e),
        },
    };

    let header = match CartridgeHeader::new(
        opts.entry_point.unwrap_or(DEFAULT_ENTRY_POINT),
        name,
        opts.game_code.unwrap_or(DEFAULT_GAME_CODE),
        opts.maker_code.unwrap_or(DEFAULT_MAKER_CODE),
        DEFAULT_DEVICE_TYPE,
        opts.version.unwrap_or(DEFAULT_SOFTWARE_VERSION),
    ) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("error: failed to build header: {e}");
            return ExitCode::FAILURE;
        }
    };

    match write_rom(&header, &opts.binary, &opts.output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn write_rom(header: &CartridgeHeader, binary: &Path, output: &Path) -> Result<(), String> {
    // Resolve the input path and reject an identical output.
    let input_path = fs::canonicalize(binary).map_err(|e| format!("{}: {e}", binary.display()))?;

    match fs::canonicalize(output) {
        Ok(output_path) if input_path == output_path => {
            return Err("input and output refer to the same file".into());
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => {
            return Err(format!("{}: {e}", output.display()));
        }
    }

    let mut input = File::open(binary)
        .map(BufReader::new)
        .map_err(|e| format!("{}: {e}", binary.display()))?;

    // Create the temporary ROM in the output directory.
    // Keeping both files on the same filesystem allows a rename.
    let directory = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("system clock error: {e}"))?
        .as_nanos();

    let mut temporary = None;

    for attempt in 0..128 {
        let path = directory.join(format!(
            ".cartridge-{}-{timestamp}-{attempt}.tmp",
            std::process::id()
        ));

        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => {
                temporary = Some((path, file));
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                continue;
            }
            Err(e) => {
                return Err(format!("{}: {e}", path.display()));
            }
        }
    }

    let (temp_path, temp_file) = temporary.ok_or("failed to create a unique temporary ROM")?;

    let mut guard = TemporaryRom {
        path: temp_path,
        committed: false,
    };

    // Write the complete ROM into the temporary file.
    let mut out = BufWriter::new(temp_file);

    header
        .write(&mut out)
        .map_err(|e| format!("failed to write header: {e}"))?;

    out.seek(SeekFrom::Start(HEADER_SIZE))
        .map_err(|e| format!("failed to seek: {e}"))?;

    io::copy(&mut input, &mut out).map_err(|e| format!("failed to copy binary: {e}"))?;

    // Flush the buffer, retrieve the file, and sync its contents.
    out.flush()
        .map_err(|e| format!("failed to flush ROM: {e}"))?;

    let file = out
        .into_inner()
        .map_err(|e| format!("failed to finalize ROM: {e}"))?;

    file.sync_all()
        .map_err(|e| format!("failed to sync ROM: {e}"))?;

    // Close handles before renaming, especially for Windows.
    drop(file);
    drop(input);

    // Publish the completed ROM.
    fs::rename(&guard.path, output).map_err(|e| format!("failed to rename ROM: {e}"))?;

    guard.committed = true;

    Ok(())
}

struct TemporaryRom {
    path: PathBuf,
    committed: bool,
}

impl Drop for TemporaryRom {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use crate::cli::{fail, help};

const GEN_HELP: &str = "\
Usage: cartridge hdr gen [OPTIONS]

Options:
  -b, --binary FILE      Input binary file [required]
  -o, --output FILE      Output ROM filename [required]
  -n, --name TEXT        Internal cartridge name, max 12 chars (default: filename)
      --game-code TEXT   4-character game code
      --maker-code TEXT  2-character maker code
      --version N        Software version, 0-255
  -h, --help             Show this message and exit";

struct GenOpts {
	binary: PathBuf,
	output: PathBuf,
	name: Option<String>,
	game_code: Option<[u8; 4]>,
	maker_code: Option<[u8; 2]>,
	version: Option<u8>,
}

/// Ok(None) means --help was requested.
pub fn parse_gen(args: impl IntoIterator<Item = OsString>) -> Result<Option<GenOpts>, String> {
	let mut it = args.into_iter();
	let (mut binary, mut output) = (None, None);
	let (mut name, mut game_code, mut maker_code, mut version) = (None, None, None, None);

	while let Some(arg) = it.next() {
		let flag = arg.to_str().ok_or("unexpected non-UTF-8 argument")?;
		match flag {
			"-h" | "--help" => return Ok(None),
			"-b" | "--binary" => binary = Some(PathBuf::from(value(flag, &mut it)?)),
			"-o" | "--output" => output = Some(PathBuf::from(value(flag, &mut it)?)),
			"-n" | "--name" => name = Some(text(flag, &mut it)?),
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

fn fixed_ascii<const N: usize>(flag: &str, s: &str) -> Result<[u8; N], String> {
	if !s.is_ascii() || s.len() != N {
		return Err(format!("{flag}: expected exactly {N} ASCII characters"));
	}
	let mut out = [0u8; N];
	out.copy_from_slice(s.as_bytes());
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
	
	
	
	ExitCode::SUCCESS
}
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::{Command, ExitCode, ExitStatus};

use crate::cli::{fail, help};
use crate::cli::helpers::value;

const EMU_HELP: &str = "\
Usage: cartridge emu [OPTIONS]

Launch the GBA emulator.

Options:
  -r, --rom FILE       ROM to launch (default: test.gba)
  -e, --emulator FILE  Emulator executable (default: ayydbg)
  -h, --help           Show this message and exit";

struct EmuOpts {
	rom: Option<PathBuf>,
	emulator: Option<PathBuf>,
}

/// Parse emulator command arguments.
/// Ok(None) means help was requested.
fn parse_emu(
	mut args: impl Iterator<Item = OsString>,
) -> Result<Option<EmuOpts>, String>{
	let (mut rom, mut emulator) = (None, None);

	while let Some(arg) = args.next() {
		let flag = arg.to_str().ok_or("unexpected non-UTF-8 argument")?;
		match flag {
			"-h" | "--help" => return Ok(None),
			"-e" | "--emulator" => emulator = Some(PathBuf::from(value(flag, &mut args)?)),
			"-r" | "--rom" => rom = Some(PathBuf::from(value(flag, &mut args)?)),
			_ => return Err(format!("unknown option: {flag}")),
		}
	}

	Ok(Some(EmuOpts {
		rom,
		emulator,
	}))
}

/// CLI entry point for `cartridge emu`.
pub fn run(
	args: impl Iterator<Item = OsString>,
) -> ExitCode{
	match parse_emu(args) {
		Ok(None) => help(EMU_HELP),
		Ok(Some(opts)) => match launch_emulator(&opts) {
			Ok(status) if status.success() => ExitCode::SUCCESS,
			Ok(status) => {
				eprintln!("error: emulator exited with status {status}");
				ExitCode::FAILURE
			}
			Err(e) => {
				eprintln!("error: failed to launch emulator: {e}");
				ExitCode::FAILURE
			}
		},
		Err(e) => fail(EMU_HELP, &e),
	}
}

/// Launch the configured emulator.
fn launch_emulator(
	opts: &EmuOpts,
) -> io::Result<ExitStatus>{
	let emulator = opts.emulator.clone().unwrap_or(PathBuf::from("ayydbg"));
	let rom = opts.rom.clone().unwrap_or(PathBuf::from("test.gba"));
	Command::new(emulator).arg("--rom").arg(rom).status()
}
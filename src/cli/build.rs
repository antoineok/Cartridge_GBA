use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, ExitStatus};
use crate::cli::{help};

const BUILD_HELP: &str = "\
Usage: cartridge build [PATH]

Arguments:
  PATH       Project directory containing the Makefile (default: .)

Options:
  -h, --help    Show this message and exit";

/// CLI entry point for `cartridge build`.
pub fn run(mut args: impl Iterator<Item = OsString>) -> ExitCode {
	let folder = match args.next() {
		None => PathBuf::from("."),
		Some(arg) if matches!(arg.to_str(), Some("--help" | "-h")) => {
			return help(BUILD_HELP);
		}
		Some(arg) => PathBuf::from(arg),
	};

	match run_make(&folder) {
		Ok(status) if status.success() => ExitCode::SUCCESS,
		Ok(status) => {
			eprintln!("error: make failed with status {status}");
			ExitCode::FAILURE
		}
		Err(e) => {
			eprintln!("error: failed to execute make: {e}");
			ExitCode::FAILURE
		}
	}
}

/// Invoke the project build system.
fn run_make(folder: &Path) -> io::Result<ExitStatus> {
	Command::new("make")
		.current_dir(folder)
		.status()
}
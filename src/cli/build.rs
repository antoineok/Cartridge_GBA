use std::ffi::OsString;
use std::io;
use std::process::{Command, ExitCode, ExitStatus};
use crate::cli::{fail, help};

const BUILD_HELP: &str = "\
Usage: cartridge build [OPTIONS]

Build the current GBA project.

Options:
  -h, --help    Show this message and exit";

/// CLI entry point for `cartridge build`.
pub fn run(mut args: impl Iterator<Item = OsString>) -> ExitCode{

	match args.next() {
		None => match run_make() {
			Ok(status) if status.success() => ExitCode::SUCCESS,
			Ok(status) => {
				eprintln!("error: make failed with status {status}");
				ExitCode::FAILURE
			}
			Err(e) => {
				eprintln!("error: failed to execute make: {e}");
				ExitCode::FAILURE
			}
		},
		Some(arg) => {
			match arg.to_str() {
				Some("--help" | "-h") => help(BUILD_HELP),
				Some(other) => fail(BUILD_HELP, &format!("unknown command: {other}")),
				None => fail(BUILD_HELP, "argument must be valid UTF-8"),
			}
		}
	}
}

/// Invoke the project build system.
fn run_make() -> io::Result<ExitStatus>{
	Command::new("make").status()
}
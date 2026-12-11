use std::env::args_os;
use std::ffi::OsString;
use std::process::ExitCode;

mod cartridge;
mod cli;
mod conv;
mod io;

fn main() -> ExitCode {
    let args: Vec<OsString> = args_os().skip(1).collect();
    cli::run(args)
}

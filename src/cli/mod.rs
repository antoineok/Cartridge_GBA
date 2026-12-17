mod build;
mod conv;
mod emu;
mod header;
mod helpers;

use std::ffi::OsString;
use std::process::ExitCode;

const HELP: &str = "\
Usage: cartridge <command>

Commands:
  hdr    Header tools
  conv   Convert fonts to GBF
  build  Build the rom
  emu    Run a rom in an emulator

Options:
  --help  Show this help";

pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let mut args = args.into_iter();

    match args.next() {
        None => help(HELP),
        Some(arg) => match arg.to_str() {
            Some("--help") | Some("-h") => help(HELP),
            Some("hdr") => header::run(args),
            Some("conv") => conv::run(args),
            Some("build") => build::run(args),
            Some("emu") => emu::run(args),
            Some(other) => fail(HELP, &format!("unknown command: {other}")),
            None => fail(HELP, "argument must be valid UTF-8"),
        }
    }
}

fn help(text: &str) -> ExitCode {
    println!("{text}");
    ExitCode::SUCCESS
}

fn fail(usage: &str, msg: &str) -> ExitCode {
    eprintln!("error: {msg}\n\n{usage}");
    ExitCode::from(2)
}

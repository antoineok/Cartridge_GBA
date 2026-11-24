mod dump;
mod generate;

use crate::cli::{fail, help};
use std::ffi::OsString;
use std::process::ExitCode;

const HDR_HELP: &str = "\
Usage: cartridge hdr <command>

Commands:
  dump <file>   Dump headers
  gen [options]     Generate a header

Options:
  --help  Show this help";
pub fn run(mut args: impl Iterator<Item = OsString>) -> ExitCode {

    match args.next() {
        None => help(HDR_HELP),
        Some(arg) => match arg.to_str() {
            Some("--help") | Some("-h") => help(HDR_HELP),
            Some("dump") => dump::run(args),
            Some("gen") => generate::run(args),
            Some(other) => fail(HDR_HELP, &format!("unknown command: {other}")),
            None => fail(HDR_HELP, "argument must be valid UTF-8"),
        }
    }
}

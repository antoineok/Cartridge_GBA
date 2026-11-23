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
    match args.next().as_deref().and_then(|a| a.to_str()) {
        None | Some("--help") | Some("-h") => help(HDR_HELP),
        Some("dump") => dump::run(args),
        Some("gen") => generate::run(args),
        Some(other) => fail(HDR_HELP, &format!("unknown command: {other}")),
    }
}

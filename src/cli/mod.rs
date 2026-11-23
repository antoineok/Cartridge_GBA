mod header;

use std::ffi::OsString;
use std::process::ExitCode;

const HELP: &str = "\
Usage: cartridge <command>

Commands:
  hdr    Header tools

Options:
  --help  Show this help";

pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let mut args = args.into_iter();
    match args.next().as_deref().and_then(|a| a.to_str()) {
        None | Some("--help") | Some("-h") => help(HELP),
        Some("hdr") => header::run(args),
        Some(other) => fail(HELP, &format!("unknown command: {other}")),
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

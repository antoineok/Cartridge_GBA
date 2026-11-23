use crate::cartridge::header::CartridgeHeader;
use crate::cli::fail;
use crate::cli::header::HDR_HELP;
use std::ffi::OsString;
use std::fs;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub fn run(mut args: impl Iterator<Item = OsString>) -> ExitCode {
    let Some(file) = args.next() else {
        return fail(HDR_HELP, "dump: missing file");
    };
    if args.next().is_some() {
        return fail(HDR_HELP, "dump: too many arguments, expected one file");
    }
    let file = PathBuf::from(file);
    dump(&file)
}
fn dump(path: &Path) -> ExitCode {
    // Exists and is a regular file (metadata follows symlinks)
    match fs::metadata(path) {
        Ok(m) if m.is_file() => {}
        Ok(_) => return fail(HDR_HELP, &format!("{}: not a file", path.display())),
        Err(e) => return fail(HDR_HELP, &format!("{}: {e}", path.display())),
    }

    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return fail(HDR_HELP, &format!("{}: {e}", path.display())),
    };

    let h = match CartridgeHeader::read(&mut file) {
        Ok(h) => h,
        Err(e) => return fail(HDR_HELP, &format!("{}: {e}", path.display())),
    };
    let v = h.validate();

    let title = String::from_utf8_lossy(&h.game_title);
    let title = title.trim_end_matches('\0');

    const DEBUG_IDX: usize = 0x98;
    const DEBUG_MASK: u8 = 0b1000_0100;
    const KEY_IDX: usize = 0x9A;
    const KEY_MASK: u8 = 0b0000_0011;
    let is_debug = (h.nintendo_logo[DEBUG_IDX] & DEBUG_MASK) == DEBUG_MASK;
    let cartridge_key_msb = h.nintendo_logo[KEY_IDX] & KEY_MASK;

    println!("{}:", path.display());
    println!("├── entry:");
    println!("│   ├── valid: {}", v.entry_point);
    println!("│   ├── raw: {:#010X}", h.entry_point_instruction());
    match h.entry_point_address() {
        Some(address) => println!("│   └── address: {address:#X}"),
        None => println!("│   └── address: unknown"),
    }
    println!("├── nintendo logo:");
    println!("│   ├── debug: {}", is_debug);
    println!("│   ├── cartridge key: {:#04b}", cartridge_key_msb);
    println!("│   └── status: {}", status(v.nintendo_logo));
    println!("├── game title: {title}");
    println!("├── game code: {}", String::from_utf8_lossy(&h.game_code));
    println!("├── maker code: {}", String::from_utf8_lossy(&h.maker_code));
    println!("├── fixed value: {}", status(v.fixed_value));
    println!("├── main unit code: {:02X}", h.main_unit_code);
    println!("├── device type: {:02X}", h.device_type);
    println!("├── reserved 1: {}", status(v.reserved_1));
    println!("├── reserved 2: {}", status(v.reserved_2));
    println!("├── software version: {:02X}", h.software_version);
    println!("└── checksum:");
    println!("    ├── valid: {}", v.complement_check);
    println!("    ├── stored: {:#04X}", h.complement_check);
    println!(
        "    └── calculated: {:#04X}",
        h.calculate_complement_check()
    );

    ExitCode::SUCCESS
}

fn status(ok: bool) -> &'static str {
    if ok { "valid" } else { "invalid" }
}

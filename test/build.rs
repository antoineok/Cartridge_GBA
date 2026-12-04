use std::{env, path::PathBuf};

fn main() {
	let linker_script = PathBuf::from(
		env::var("CARGO_MANIFEST_DIR").unwrap(),
	)
		.join("gba.ld");

	println!("cargo::rerun-if-changed=gba.ld");
	println!(
		"cargo::rustc-link-arg-bin=gba-test=-T{}",
		linker_script.display()
	);
}
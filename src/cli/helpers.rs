use std::ffi::OsString;

pub(super) fn value(flag: &str, it: &mut impl Iterator<Item = OsString>) -> Result<OsString, String> {
	it.next().ok_or_else(|| format!("{flag}: missing value"))
}
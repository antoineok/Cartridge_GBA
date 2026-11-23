use std::io::{Error, Write};

macro_rules! write {
	($($name:ident => $ty:ty),* $(,)?) => {$(
		pub fn $name<T: Write>(data: &mut T, value: $ty) -> Result<(), Error> {
			data.write_all(&value.to_le_bytes())?;
			Ok(())
		}
    )*};
}

write! {
    write_u8 => u8,
    write_u16 => u16,
    write_u32 => u32,
    write_u64 => u64,
    write_i8 => i8,
    write_i16 => i16,
    write_i32 => i32,
    write_i64 => i64,
    write_f32 => f32,
    write_f64 => f64,
}

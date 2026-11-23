use std::io::{Error, Read};

macro_rules! read {
    ($($name:ident => $ty:ty),* $(,)?) => {$(
		pub fn $name<T: Read>(data: &mut T) -> Result<$ty, Error> {
			let mut raw = [0; size_of::<$ty>()];
			data.read_exact(&mut raw)?;
			Ok(<$ty>::from_le_bytes(raw))
		}
    )*};
}

read! {
    read_u8 => u8,
    read_u16 => u16,
    read_u32 => u32,
    read_u64 => u64,
    read_i8 => i8,
    read_i16 => i16,
    read_i32 => i32,
    read_i64 => i64,
    read_f32 => f32,
    read_f64 => f64,
}

use crate::cartridge::header::CartridgeHeader;
use crate::io::reader::{read_u8, read_u32};
use std::io::{Error, Read, Seek, SeekFrom};

impl CartridgeHeader {
    pub fn read<R: Read + Seek>(reader: &mut R) -> Result<Self, Error> {
        reader.seek(SeekFrom::Start(0))?;
        let entry_point = read_u32(reader)?;
        let mut nintendo_logo = [0x00; 156];
        reader.read_exact(&mut nintendo_logo)?;
        let mut game_title = [0x00; 12];
        reader.read_exact(&mut game_title)?;
        let mut game_code = [0x00; 4];
        reader.read_exact(&mut game_code)?;
        let mut maker_code = [0x00; 2];
        reader.read_exact(&mut maker_code)?;
        let fixed_value = read_u8(reader)?;
        let main_unit_code = read_u8(reader)?;
        let device_type = read_u8(reader)?;
        let mut reserved_1 = [0x00; 7];
        reader.read_exact(&mut reserved_1)?;
        let software_version = read_u8(reader)?;
        let complement_check = read_u8(reader)?;
        let mut reserved_2 = [0x00; 2];
        reader.read_exact(&mut reserved_2)?;
        Ok(Self {
            entry_point,
            nintendo_logo,
            game_title,
            game_code,
            maker_code,
            fixed_value,
            main_unit_code,
            device_type,
            reserved_1,
            software_version,
            complement_check,
            reserved_2,
        })
    }
}

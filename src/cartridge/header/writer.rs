use crate::cartridge::header::CartridgeHeader;
use crate::io::writer::{write_u8, write_u32};
use std::io::{Error, Seek, SeekFrom, Write};

impl CartridgeHeader {
    pub fn write<W: Write + Seek>(&self, writer: &mut W) -> Result<(), Error> {
        writer.seek(SeekFrom::Start(0))?;
        write_u32(writer, self.entry_point)?;
        writer.write_all(&self.nintendo_logo)?;
        writer.write_all(&self.game_title)?;
        writer.write_all(&self.game_code)?;
        writer.write_all(&self.maker_code)?;
        write_u8(writer, self.fixed_value)?;
        write_u8(writer, self.main_unit_code)?;
        write_u8(writer, self.device_type)?;
        writer.write_all(&self.reserved_1)?;
        write_u8(writer, self.software_version)?;
        write_u8(writer, self.complement_check)?;
        writer.write_all(&self.reserved_2)?;
        Ok(())
    }
}

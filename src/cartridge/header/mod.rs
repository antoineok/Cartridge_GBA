pub mod consts;
pub mod reader;
pub mod validator;
pub mod writer;

use crate::cartridge::header::consts::{FIXED_VALUE, MAIN_UNIT_CODE, RESERVED_1, RESERVED_2};
use consts::NINTENDO_LOGO;
use std::io::{Error, ErrorKind};

#[derive(Debug, Clone)]
pub struct CartridgeHeader {
    /// Raw ARM `B` instruction, kept as-is so read/write is lossless.
    entry_point: u32,
    pub nintendo_logo: [u8; 156],
    pub game_title: [u8; 12],
    pub game_code: [u8; 4],
    pub maker_code: [u8; 2],
    pub fixed_value: u8,
    pub main_unit_code: u8,
    pub device_type: u8,
    pub reserved_1: [u8; 7],
    pub software_version: u8,
    pub complement_check: u8,
    pub reserved_2: [u8; 2],
}

const ARM_PC_OFFSET: u32 = 8;
const INSTRUCTION_LEN: u32 = 4;
const BRANCH_OPCODE: u32 = 0xEA00_0000;
const OPCODE_MASK: u32 = 0xFF00_0000;
const OFFSET_MASK: u32 = 0x00FF_FFFF;
const OFFSET_SIGN_BIT: u32 = 0x0080_0000;

impl CartridgeHeader {
    /// Decodes an unconditional `B` instruction into its ROM-relative target address.
    ///
    /// Backward branches are decoded too (e.g. `0xEAFFFFFF` → `0x04`). Returns `None` if
    /// the word is not an unconditional `B`, or if the target would be before offset 0.
    /// A decoded address is not necessarily a valid entry point; see
    /// [`Self::validate_entry_point`].
    pub fn decode_entry_point(instruction: u32) -> Option<u32> {
        if instruction & OPCODE_MASK != BRANCH_OPCODE {
            return None;
        }
        // Sign-extend the 24-bit immediate before scaling, so negative offsets don't wrap.
        let offset = i64::from(((instruction << 8) as i32) >> 8);
        let target = offset * i64::from(INSTRUCTION_LEN) + i64::from(ARM_PC_OFFSET);
        u32::try_from(target).ok()
    }

    /// Encodes a target address into an unconditional forward `B` instruction.
    /// Returns `None` if the address is misaligned or out of forward-branch range.
    pub fn encode_entry_point(address: u32) -> Option<u32> {
        let displacement = address.checked_sub(ARM_PC_OFFSET)?;
        if displacement % INSTRUCTION_LEN != 0 {
            return None;
        }
        let offset = displacement / INSTRUCTION_LEN;
        if offset & !(OFFSET_MASK & !OFFSET_SIGN_BIT) != 0 {
            return None;
        }
        Some(BRANCH_OPCODE | offset)
    }

    /// The raw instruction stored at offset 0 of the header.
    pub fn entry_point_instruction(&self) -> u32 {
        self.entry_point
    }

    /// The decoded branch target (see [`Self::decode_entry_point`]). `Some` does not
    /// imply the target is valid; use [`Self::validate_entry_point`] for that.
    pub fn entry_point_address(&self) -> Option<u32> {
        Self::decode_entry_point(self.entry_point)
    }

    pub fn set_entry_point_address(&mut self, address: u32) -> Result<(), Error> {
        self.entry_point = Self::encode_entry_point(address).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                format!("entry point {address:#X} cannot be encoded as a forward branch"),
            )
        })?;
        Ok(())
    }

    pub fn new(
        entry_point_address: u32,
        game_title: [u8; 12],
        game_code: [u8; 4],
        maker_code: [u8; 2],
        device_type: u8,
        software_version: u8,
    ) -> Result<Self, Error> {
        let mut header = Self {
            entry_point: 0,
            nintendo_logo: NINTENDO_LOGO,
            game_title,
            game_code,
            maker_code,
            fixed_value: FIXED_VALUE,
            main_unit_code: MAIN_UNIT_CODE,
            device_type,
            reserved_1: RESERVED_1,
            software_version,
            complement_check: 0,
            reserved_2: RESERVED_2,
        };

        header.set_entry_point_address(entry_point_address)?;
        header.complement_check = header.calculate_complement_check();

        Ok(header)
    }
}

impl Default for CartridgeHeader {
    fn default() -> Self {
        Self {
            entry_point: 0,
            nintendo_logo: [0u8; 156],
            game_title: [0u8; 12],
            game_code: [0u8; 4],
            maker_code: [0u8; 2],
            fixed_value: 0,
            main_unit_code: 0,
            device_type: 0,
            reserved_1: [0u8; 7],
            software_version: 0,
            complement_check: 0,
            reserved_2: [0u8; 2],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CartridgeHeader;

    fn header_with(instruction: u32) -> CartridgeHeader {
        CartridgeHeader {
            entry_point: instruction,
            ..Default::default()
        }
    }

    #[test]
    fn decode_and_validate() {
        let cases = [
            (0xEA00_002E, Some(0xC0), true),
            (0xEA00_007F, Some(0x204), true),
            (0xEA00_0000, Some(0x08), false),
            (0xEAFF_FFFF, Some(0x04), false),
            (0xEAFF_FFFE, Some(0x00), false),
            (0xEAFF_FFFD, None, false),
            (0x1234_5678, None, false),
        ];
        for (instruction, address, valid) in cases {
            let h = header_with(instruction);
            assert_eq!(h.entry_point_address(), address, "{instruction:#010X}");
            assert_eq!(h.validate_entry_point(), valid, "{instruction:#010X}");
            assert_eq!(h.entry_point_instruction(), instruction);
        }
    }

    #[test]
    fn encode_round_trip() {
        assert_eq!(CartridgeHeader::encode_entry_point(0xC0), Some(0xEA00_002E));
        assert_eq!(
            CartridgeHeader::encode_entry_point(0x204),
            Some(0xEA00_007F)
        );
        assert_eq!(CartridgeHeader::encode_entry_point(0xC2), None);
        assert_eq!(CartridgeHeader::encode_entry_point(0x04), None);
        assert_eq!(CartridgeHeader::decode_entry_point(0xEA00_002E), Some(0xC0));
        assert_eq!(
            CartridgeHeader::decode_entry_point(0xEA00_007F),
            Some(0x204)
        );
    }

    #[test]
    fn new_rejects_unencodable_address() {
        let err = CartridgeHeader::new(0xC1, [0; 12], [0; 4], [0; 2], 0, 0).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }
}

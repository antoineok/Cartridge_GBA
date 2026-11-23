use crate::cartridge::header::{CartridgeHeader, consts::NINTENDO_LOGO};

#[derive(Debug, Clone, Copy)]
pub struct HeaderValidation {
    pub entry_point: bool,
    pub nintendo_logo: bool,
    pub fixed_value: bool,
    pub main_unit_code: bool,
    pub device_type: bool,
    pub reserved_1: bool,
    pub reserved_2: bool,
    pub complement_check: bool,
}

impl CartridgeHeader {
    pub fn validate(&self) -> HeaderValidation {
        HeaderValidation {
            entry_point: self.validate_entry_point(),
            nintendo_logo: self.validate_nintendo_logo(),
            fixed_value: self.validate_fixed_value(),
            main_unit_code: self.validate_main_unit_code(),
            device_type: self.validate_device_type(),
            reserved_1: self.validate_reserved_1(),
            reserved_2: self.validate_reserved_2(),
            complement_check: self.validate_complement_check(),
        }
    }

    pub fn validate_entry_point(&self) -> bool {
        let minimum_entry_point = 0x0000_00C0;
        self.entry_point_address()
            .is_some_and(|address| address >= minimum_entry_point)
    }

    pub fn validate_nintendo_logo(&self) -> bool {
        let debug_mask = 0b1000_0100;
        let debug_byte = 0x98;
        let cartridge_key_mask = 0b0000_0011;
        let cartridge_key_byte = 0x9A;

        let check_mask =
            |actual: u8, expected: u8, mask: u8| (actual & !mask) == (expected & !mask);
        for i in 0..NINTENDO_LOGO.len() {
            if i == debug_byte {
                if !check_mask(self.nintendo_logo[i], NINTENDO_LOGO[i], debug_mask) {
                    return false;
                }
                continue;
            } else if i == cartridge_key_byte {
                if !check_mask(self.nintendo_logo[i], NINTENDO_LOGO[i], cartridge_key_mask) {
                    return false;
                }
                continue;
            }
            if self.nintendo_logo[i] != NINTENDO_LOGO[i] {
                return false;
            }
        }
        true
    }

    pub fn validate_fixed_value(&self) -> bool {
        self.fixed_value == 0x96
    }

    pub fn validate_main_unit_code(&self) -> bool {
        self.main_unit_code == 0x00
    }

    pub fn validate_device_type(&self) -> bool {
        let mask = 0b0111_1111;
        let masked = self.device_type & mask;
        masked == 0x00
    }

    pub fn validate_reserved_1(&self) -> bool {
        self.reserved_1.iter().all(|&byte| byte == 0)
    }

    pub fn validate_reserved_2(&self) -> bool {
        self.reserved_2.iter().all(|&byte| byte == 0)
    }

    pub fn calculate_complement_check(&self) -> u8 {
        let mut data = [0u8; 29];
        data[0..12].copy_from_slice(&self.game_title);
        data[12..16].copy_from_slice(&self.game_code);
        data[16..18].copy_from_slice(&self.maker_code);
        data[18] = self.fixed_value;
        data[19] = self.main_unit_code;
        data[20] = self.device_type;
        data[21..28].copy_from_slice(&self.reserved_1);
        data[28] = self.software_version;

        let sum = data.iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
        0u8.wrapping_sub(0x19).wrapping_sub(sum)
    }

    pub fn validate_complement_check(&self) -> bool {
        self.complement_check == self.calculate_complement_check()
    }
}

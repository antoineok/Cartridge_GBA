pub mod consts;
pub mod reader;
pub mod validator;
pub mod writer;

use consts::NINTENDO_LOGO;
use crate::cartridge::header::consts::{FIXED_VALUE, MAIN_UNIT_CODE, RESERVED_1, RESERVED_2};

#[derive(Debug, Clone)]
pub struct CartridgeHeader {
	pub entry_point: u32,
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

impl CartridgeHeader {

	pub fn get_entry_point(&self) -> u32 {
		self.entry_point
	}

	pub fn get_entry_point_address(&self) -> u32 {
		let arm_pc = 8;
		let instruction_len = 4;

		let immediate_mask = 0x00FF_FFFF;

		let immediate = self.entry_point & immediate_mask;
		let displacement = immediate * instruction_len;
		displacement + arm_pc
	}

	pub fn new(entry_point: u32, game_title: [u8; 12], game_code: [u8; 4], maker_code: [u8; 2], device_type: u8, software_version: u8) -> Self {
		let mut header = Self {
			entry_point,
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
			reserved_2: RESERVED_2
		};

		header.complement_check = header.calculate_complement_check();

		header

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
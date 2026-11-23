use std::io::{Error, ErrorKind};

pub mod reader;
pub mod writer;

pub fn invalid_data(message: String) -> Error {
    Error::new(ErrorKind::InvalidData, message)
}

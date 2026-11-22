use std::fmt;

use object::elf::FileHeader32;
use object::read::elf::{FileHeader, SectionHeader};

use crate::evidence::Evidence;
use crate::section::Section;

#[derive(Debug)]
pub struct Error(object::read::Error);

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid ELF: {}", self.0)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

pub fn load(bytes: &[u8]) -> Result<Evidence, Error> {
    let file_header = FileHeader32::<object::Endianness>::parse(bytes).map_err(Error)?;
    let endian = file_header
        .endian()
        .expect("a parsed header has a valid byte order");
    let section_headers = file_header.section_headers(endian, bytes).map_err(Error)?;
    let name_table = file_header
        .section_strings(endian, bytes, section_headers)
        .unwrap_or_default();

    let sections = section_headers
        .iter()
        .zip(0u32..)
        .map(|(section_header, section_index)| {
            let name_bytes = section_header.name(endian, name_table).unwrap_or_default();
            let name = String::from_utf8_lossy(name_bytes).into_owned();

            Section::new(section_index, name)
        })
        .collect();

    Ok(Evidence::new(sections))
}

use std::option::Option;
use std::string::String;
use std::vec::Vec;

pub(crate) struct FileRow {
    pub(crate) id: u64,
    pub(crate) stamp: u64,
    pub(crate) vector: Vec<u8>,
    pub(crate) source: (String, u64, u64),
    pub(crate) checksum: Option<u64>,
}

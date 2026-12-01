use std::clone::Clone;
use std::option::Option;
use std::string::String;
use std::vec::Vec;

#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub(crate) id: u64,
    pub(crate) stamp: u64,
    pub(crate) vector: Vec<u16>,
    pub(crate) file: String,
    pub(crate) start: u64,
    pub(crate) end: u64,
    pub(crate) checksum: Option<u64>,
}

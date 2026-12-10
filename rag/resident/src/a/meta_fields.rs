use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub(crate) struct MetaFields {
    pub(crate) target_file: String,
    pub(crate) char_start: u64,
    pub(crate) char_end: u64,
    /// Opaque, writer-defined bytes; empty when absent.
    pub(crate) extension: Vec<u8>,
}

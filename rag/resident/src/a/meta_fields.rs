use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub(crate) struct MetaFields {
    pub(crate) target_file: String,
    pub(crate) char_start: u64,
    pub(crate) char_end: u64,
}

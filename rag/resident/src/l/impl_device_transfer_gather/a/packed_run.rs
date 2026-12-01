use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option;
use std::vec::Vec;

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct PackedRun {
    pub(crate) entries: Vec<EntryId>,
    pub(crate) stamps: Vec<Option<Stamp>>,
    pub(crate) offsets: Vec<u64>,
    pub(crate) end: u64,
    pub(crate) removed: usize,
}

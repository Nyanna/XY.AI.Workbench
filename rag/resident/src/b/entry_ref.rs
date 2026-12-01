use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::marker::Copy;

/// Entry id plus section number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct EntryRef {
    pub(crate) entry: EntryId,
    pub(crate) section: u32,
}

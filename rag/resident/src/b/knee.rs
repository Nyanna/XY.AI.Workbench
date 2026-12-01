use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Knee {
    pub(crate) rank: usize,
    pub(crate) entry_id: EntryId,
    pub(crate) depth: f64,
}

use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CpuScored {
    pub(crate) entry: EntryId,
    pub(crate) score: f32,
}

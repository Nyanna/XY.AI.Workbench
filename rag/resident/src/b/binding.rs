use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Binding {
    pub(crate) entry: EntryId,
    pub(crate) slot: usize,
    pub(crate) stamp: Stamp,
}

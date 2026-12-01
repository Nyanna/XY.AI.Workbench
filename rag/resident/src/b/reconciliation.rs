use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reconciliation {
    pub(crate) removed: Vec<EntryId>,
    pub(crate) reload: Vec<EntryId>,
    pub(crate) current: usize,
    pub(crate) watermark: Stamp,
    pub(crate) clean: bool,
}

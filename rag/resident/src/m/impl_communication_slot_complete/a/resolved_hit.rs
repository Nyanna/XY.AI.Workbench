use crate::b::entry_ref::EntryRef;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ResolvedHit {
    pub(crate) entry: EntryRef,
    pub(crate) score: f32,
    pub(crate) stale: bool,
}

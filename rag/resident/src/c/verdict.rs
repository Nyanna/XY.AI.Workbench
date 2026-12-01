use crate::b::entry_identity::EntryIdentity;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Current,
    Stale { winner: EntryIdentity },
    Gone,
}

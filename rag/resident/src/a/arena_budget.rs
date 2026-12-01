use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ArenaBudget {
    pub(crate) capacity: u64,
    pub(crate) reserve: u64,
    pub(crate) live: u64,
    pub(crate) deferred: u64,
    pub(crate) headroom: u64,
    pub(crate) available: u64,
}

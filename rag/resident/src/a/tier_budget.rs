use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) struct TierBudget {
    pub(crate) total: u64,
    pub(crate) reserve: u64,
    pub(crate) headroom: u64,
}

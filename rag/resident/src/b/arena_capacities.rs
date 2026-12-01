use crate::a::arena_count::ARENA_COUNT;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::marker::Copy;

/// Configured capacities in bytes. Default: all zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ArenaCapacities {
    pub(crate) bytes: [u64; ARENA_COUNT],
}

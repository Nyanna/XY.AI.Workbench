use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::default::Default;
use std::marker::Copy;

/// Totally ordered change stamp. `Stamp(0)` is never assigned to a write or delete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub(crate) struct Stamp(pub(crate) u64);

#[cfg(test)]
#[path = "test/stamp.rs"]
mod tests;

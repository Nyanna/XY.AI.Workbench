use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum EvictionError {
    Exhausted { requested: u64, available: u64 },
}

#[cfg(test)]
#[path = "test/eviction_error.rs"]
mod tests;

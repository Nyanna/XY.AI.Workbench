use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LaunchOutcome {
    /// All queries finished.
    Hits { hits: u64 },
    /// The assigned ranges were not sufficient.
    Partial { queries_done: u32, hits: u64 },
}

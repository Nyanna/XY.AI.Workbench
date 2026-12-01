use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Opaque marker of the state a snapshot represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SnapshotToken(pub(crate) u64);

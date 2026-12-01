use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::marker::Copy;

/// Stable numeric IDs; order equals ID order. New variants only at the end with new IDs.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u32)]
pub(crate) enum ArenaKind {
    Weights = 0,
    IndexSegments = 1,
    Workspace = 2,
    Staging = 3,
    ParameterBlock = 4,
    MappedHost = 5,
}

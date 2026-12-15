use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Hierarchy level, used for error attribution and diagnostics only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LevelLevel {
    Root,
    SegmentTable,
    Segment,
    OffsetTable,
    LookupTable,
}

use crate::b::region_error::RegionError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum IndexBuildError {
    Arena(SegmentArenaError),
    Handle(RegionError),
}

use crate::e::index_build_error::IndexBuildError::Arena;
use crate::e::index_build_error::IndexBuildError::Handle;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::e::index_build_error::IndexBuildError;
use crate::b::region_error::RegionError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::fmt;

impl Display for IndexBuildError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Arena(e) => write!(f, "index build arena error: {e}"),
            Handle(e) => write!(f, "index build handle error: {e}"),
        }
    }
}

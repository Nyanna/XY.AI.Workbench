use crate::e::index_build_error::IndexBuildError;
use crate::b::region_error::RegionError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::fmt;

impl fmt::Display for IndexBuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IndexBuildError::Arena(e) => write!(f, "index build arena error: {e}"),
            IndexBuildError::Handle(e) => write!(f, "index build handle error: {e}"),
        }
    }
}

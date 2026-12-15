use crate::e::index_build_error::IndexBuildError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::convert::From;
use crate::e::index_build_error::IndexBuildError::Arena;

impl From<SegmentArenaError> for IndexBuildError {
    fn from(e: SegmentArenaError) -> Self {
        Arena(e)
    }
}

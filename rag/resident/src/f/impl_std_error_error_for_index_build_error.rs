use crate::e::index_build_error::IndexBuildError;
use crate::b::region_error::RegionError;
use crate::d::segment_arena_error::SegmentArenaError;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for IndexBuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            IndexBuildError::Arena(e) => Some(e),
            IndexBuildError::Handle(e) => Some(e),
        }
    }
}

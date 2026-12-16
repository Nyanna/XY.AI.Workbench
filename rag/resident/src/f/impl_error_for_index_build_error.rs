use crate::e::index_build_error::IndexBuildError;
use crate::b::region_error::RegionError;
use crate::d::segment_arena_error::SegmentArenaError;
use crate::e::index_build_error::IndexBuildError::Arena;
use crate::e::index_build_error::IndexBuildError::Handle;
use std::error::Error;
use std::option::Option::Some;
use std::option::Option;

impl Error for IndexBuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Arena(e) => Some(e),
            Handle(e) => Some(e),
        }
    }
}

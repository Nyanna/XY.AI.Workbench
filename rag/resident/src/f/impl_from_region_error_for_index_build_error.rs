use crate::e::index_build_error::IndexBuildError::Handle;
use crate::e::index_build_error::IndexBuildError;
use crate::b::region_error::RegionError;
use std::convert::From;

impl From<RegionError> for IndexBuildError {
    fn from(e: RegionError) -> Self {
        Handle(e)
    }
}

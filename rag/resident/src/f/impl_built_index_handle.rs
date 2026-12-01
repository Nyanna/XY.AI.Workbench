use crate::a::arena_kind::ArenaKind;
use crate::d::built_index::BuiltIndex;
use crate::a::generation::Generation;
use crate::e::index_build_error::IndexBuildError;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::c::segment::Segment;
use std::result::Result::Ok;
use std::result::Result;

impl BuiltIndex {
    pub(crate) fn handle(
        &self,
        generation: Generation,
    ) -> Result<RegionHandle, IndexBuildError> {
        Ok(
            RegionHandle::new(
                self.segment.region.arena(),
                self.segment.offset,
                self.written,
                generation,
            )?,
        )
    }
}

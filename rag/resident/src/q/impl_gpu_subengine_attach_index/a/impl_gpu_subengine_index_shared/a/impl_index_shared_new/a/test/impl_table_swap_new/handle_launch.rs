use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::IndexSegments;

pub(crate) fn handleLaunch(offset: u64, generation: u64) -> RegionHandle {
    RegionHandle::new(IndexSegments, offset, 64, Generation(generation))
        .unwrap()
}

use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;

pub(crate) fn handleLaunch(offset: u64, generation: u64) -> RegionHandle {
    RegionHandle::new(IndexSegments, offset, 64, Generation(generation))
        .unwrap()
}

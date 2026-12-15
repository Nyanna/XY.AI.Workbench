use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::IndexSegments;

pub(crate) fn regionSegment(len: u64) -> RegionHandle {
    RegionHandle::new(IndexSegments, 4096, len, Generation(1))
        .expect("region")
}

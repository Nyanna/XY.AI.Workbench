use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;

pub(crate) fn segConsistency(offset: u64) -> RegionHandle {
    RegionHandle::new(ArenaKind::IndexSegments, offset, 64, Generation(1)).unwrap()
}

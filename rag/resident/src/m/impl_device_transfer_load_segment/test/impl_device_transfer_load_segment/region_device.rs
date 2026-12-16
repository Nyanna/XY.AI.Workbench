use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;

pub(crate) fn regionDevice(offset: u64, len: u64) -> RegionHandle {
    RegionHandle::new(IndexSegments, offset, len, Generation(0)).unwrap()
}

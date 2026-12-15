use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::IndexSegments;

pub(crate) fn regionManifest(offset: u64, len: u64, gen: u64) -> RegionHandle {
    RegionHandle::new(IndexSegments, offset, len, Generation(gen)).unwrap()
}

use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::MappedHost;

pub(crate) fn regionMax(n: u64, len: u64) -> RegionHandle {
    RegionHandle::new(MappedHost, n * 4096, len, Generation(0)).unwrap()
}

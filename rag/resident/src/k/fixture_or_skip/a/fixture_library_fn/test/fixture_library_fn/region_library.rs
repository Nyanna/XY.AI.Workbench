use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;

pub(crate) fn regionLibrary(offset: u64, len: u64) -> RegionHandle {
    RegionHandle::new(ArenaKind::Workspace, offset, len, Generation::INITIAL).unwrap()
}

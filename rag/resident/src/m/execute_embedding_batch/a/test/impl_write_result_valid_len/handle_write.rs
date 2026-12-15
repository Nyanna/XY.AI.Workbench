use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::Workspace;

pub(crate) fn handleWrite(len: u64) -> RegionHandle {
    RegionHandle::new(Workspace, 4096, len, Generation(3)).unwrap()
}

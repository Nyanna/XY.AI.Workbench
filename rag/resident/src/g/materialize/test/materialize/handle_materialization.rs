use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::Workspace;

pub(crate) fn handleMaterialization() -> RegionHandle {
    RegionHandle::new(Workspace, 0, 64, Generation(1)).unwrap()
}

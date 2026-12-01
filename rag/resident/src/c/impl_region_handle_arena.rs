use crate::a::arena_kind::ArenaKind;
use crate::b::region_handle::RegionHandle;

impl RegionHandle {
    pub(crate) fn arena(&self) -> ArenaKind {
        self.arena
    }
}

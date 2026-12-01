use crate::a::arena_offset::ArenaOffset;
use crate::b::region_handle::RegionHandle;

impl RegionHandle {
    pub(crate) fn offset(&self) -> ArenaOffset {
        self.offset
    }
}

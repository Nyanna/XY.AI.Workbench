use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::g::segment_state::SegmentState;
use std::cmp::PartialEq;

impl SegmentState {
    pub(crate) fn same_region(&self, other: &RegionHandle) -> bool {
        self.region.arena() == other.arena() && self.region.offset() == other.offset()
            && self.region.len() == other.len()
            && self.region.generation() == other.generation()
    }
}

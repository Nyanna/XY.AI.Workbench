use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::IndexSegments;

impl FxEviction {
    pub(crate) fn is_live(&self, region: &RegionHandle) -> bool {
        self.allocators.allocator(IndexSegments).unwrap().is_live(region)
    }
}

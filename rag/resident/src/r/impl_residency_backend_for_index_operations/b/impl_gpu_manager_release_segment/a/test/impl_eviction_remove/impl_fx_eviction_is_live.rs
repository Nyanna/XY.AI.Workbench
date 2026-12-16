use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::b::region_handle::RegionHandle;
use crate::a::arena_kind::ArenaKind::IndexSegments;

impl FxEviction {
    pub(crate) fn is_live(&self, region: &RegionHandle) -> bool {
        self.allocators.allocator(IndexSegments).unwrap().is_live(region)
    }
}

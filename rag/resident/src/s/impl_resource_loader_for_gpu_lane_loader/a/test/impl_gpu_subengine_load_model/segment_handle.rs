use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::h::index_shared::IndexShared;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::rig_index::RigIndex;

pub(crate) fn segment_handle(rig: &RigIndex) -> RegionHandle {
    rig.shared
        .allocators()
        .shared(IndexSegments)
        .unwrap()
        .allocate(256)
        .unwrap()
}

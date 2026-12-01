use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::h::index_shared::IndexShared;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::rig_index::RigIndex;

pub(crate) fn segment_handle(rig: &RigIndex) -> RegionHandle {
    rig.shared
        .allocators()
        .shared(ArenaKind::IndexSegments)
        .unwrap()
        .allocate(256)
        .unwrap()
}

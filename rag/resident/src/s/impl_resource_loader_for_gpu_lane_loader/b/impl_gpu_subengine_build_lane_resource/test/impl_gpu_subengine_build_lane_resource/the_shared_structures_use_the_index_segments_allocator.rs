use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::e::gpu_config::GpuConfig;
use crate::h::index_shared::IndexShared;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index::RigIndex;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index_fn::rigIndex;
use crate::a::arena_kind::ArenaKind::IndexSegments;

#[test]
fn the_shared_structures_use_the_index_segments_allocator() {
    let rig = rigIndex();
    let allocator = rig.shared.allocators().shared(IndexSegments).unwrap();
    assert_eq!(allocator.capacity(), configFixture().arenas.get(ArenaKind::IndexSegments));
}

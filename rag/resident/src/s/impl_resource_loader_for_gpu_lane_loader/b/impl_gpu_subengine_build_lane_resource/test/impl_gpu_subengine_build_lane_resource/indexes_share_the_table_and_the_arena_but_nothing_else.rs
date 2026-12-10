use crate::f::allocator::Allocator;
use crate::i::eviction::Eviction;
use crate::k::gpu_services::GpuServices;
use crate::k::index_services::IndexServices;
use crate::j::manifest_store::ManifestStore;
use crate::h::mapping_store::MappingStore;
use crate::d::residency_directory::ResidencyDirectory;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index::RigIndex;
use crate::g::segment_arena::SegmentArena;
use crate::a::structure_lock::StructureLock;
use crate::g::table_swap::TableSwap;
use crate::d::update_queue::UpdateQueue;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index_fn::rigIndex;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::services::services;
use std::sync::Arc;

#[test]
fn indexes_share_the_table_and_the_arena_but_nothing_else() {
    let rig = rigIndex();
    let a = services(&rig, 0, "a");
    let b = services(&rig, 0, "b");
    assert!(Arc::ptr_eq(a.table_swap(), b.table_swap()));
    assert!(std::ptr::eq(a.arena(), b.arena()));
    assert!(!Arc::ptr_eq(a.structure_lock(), b.structure_lock()));
    assert!(!Arc::ptr_eq(a.mapping_store(), b.mapping_store()));
    assert!(!Arc::ptr_eq(a.manifests(), b.manifests()));
    assert!(!Arc::ptr_eq(a.eviction(), b.eviction()));
    assert!(!Arc::ptr_eq(a.updates(), b.updates()));
    assert!(!Arc::ptr_eq(a.residency(), b.residency()));
}

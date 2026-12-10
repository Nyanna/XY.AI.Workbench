use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DType;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::m::gpu_manager::GpuManager;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index::IndexRigIndex;
use crate::h::index_shared::IndexShared;
use crate::b::index_spec::IndexSpec;
use crate::d::reference_index::ReferenceIndex;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::entries_subengine::entriesSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index_fn::index_rigIndex;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_spec_subengine::index_specSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::put_subengine::putSubengine;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn two_indexes_share_one_segment_arena() {
    let rig = index_rigIndex();
    rig.sub.activate().unwrap();
    let other = IndexId::new("notes");
    let other_manager = Arc::new(IndexManager::new(other.clone()));
    let other_index = ReferenceIndex::new_shared(DType::F32);
    assert!(other_manager.attach(Arc::clone(& other_index) as Arc < dyn Index >));
    rig.sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .unwrap();
    rig.sub.attach_index(other.clone(), other_manager, index_specSubengine()).unwrap();
    putSubengine(&rig, &[1, 2]);
    let report = rig.sub.ensure_entries(&rig.id, &entriesSubengine(&[1, 2])).unwrap();
    assert_eq!(report.loaded, entriesSubengine(& [1, 2]));
    let first = rig.sub.index_memory(&rig.id).unwrap();
    let second = rig.sub.index_memory(&other).unwrap();
    assert!(first.gpu.segment_count() >= 1);
    assert_eq!(second.gpu.segment_count(), 0);
    let used = rig
        .sub
        .segments
        .lock()
        .unwrap()
        .as_ref()
        .map(|s| s.allocators().shared(ArenaKind::IndexSegments).unwrap().available());
    assert!(used.unwrap() < configFixture().arenas.get(ArenaKind::IndexSegments));
}

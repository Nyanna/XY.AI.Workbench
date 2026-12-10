use crate::f::gpu_error::GpuError;
use crate::m::gpu_manager::GpuManager;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index::IndexRigIndex;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index_fn::index_rigIndex;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_spec_subengine::index_specSubengine;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn attach_stores_the_memory_and_loads_nothing() {
    let rig = index_rigIndex();
    rig.sub.activate().unwrap();
    let writes_before = rig.backend.visible_writes.load(Ordering::SeqCst);
    let memory = rig
        .sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .unwrap();
    assert!(Arc::ptr_eq(& memory, & rig.sub.index_memory(& rig.id).unwrap()));
    assert_eq!(rig.backend.visible_writes.load(Ordering::SeqCst), writes_before);
    assert_eq!(memory.gpu.segment_count(), 0);
    assert_eq!(memory.gpu.resident_bytes(), 0);
    assert!(! rig.sub.is_loaded(ResourceKind::Index, None));
    assert!(rig.sub.index_memory(& IndexId::new("other")).is_none());
}

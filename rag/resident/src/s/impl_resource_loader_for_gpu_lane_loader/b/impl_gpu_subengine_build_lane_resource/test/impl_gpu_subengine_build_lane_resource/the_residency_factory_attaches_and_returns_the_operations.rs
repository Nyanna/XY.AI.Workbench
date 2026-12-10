use crate::g::backend_factory::BackendFactory;
use crate::a::entry_id::EntryId;
use crate::m::gpu_manager::GpuManager;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index::IndexRigIndex;
use crate::b::index_spec::IndexSpec;
use crate::e::residency_backend::ResidencyBackend;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index_fn::index_rigIndex;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_spec_subengine::index_specSubengine;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn the_residency_factory_attaches_and_returns_the_operations() {
    let rig = index_rigIndex();
    rig.sub.activate().unwrap();
    let factory: Arc<dyn BackendFactory> = Arc::clone(&rig.sub)
        as Arc<dyn BackendFactory>;
    let backend = factory
        .create(&rig.id, &index_specSubengine(), Arc::clone(&rig.manager))
        .unwrap();
    let memory = rig.sub.index_memory(&rig.id).unwrap();
    assert!(! backend.pending());
    assert!(! backend.is_resident(EntryId(1)));
    assert_eq!(memory.gpu.segment_count(), 0);
    let err = factory
        .create(&rig.id, &index_specSubengine(), Arc::clone(&rig.manager))
        .err()
        .unwrap();
    assert!(err.contains("bereits angebunden"), "{err}");
}

use crate::f::gpu_error::GpuError;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index::IndexRigIndex;
use crate::b::index_spec::IndexSpec;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index_fn::index_rigIndex;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_spec_subengine::index_specSubengine;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn an_invalid_spec_stores_nothing() {
    let rig = index_rigIndex();
    rig.sub.activate().unwrap();
    let mut spec = index_specSubengine();
    spec.dim = 0;
    let err = rig
        .sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), spec)
        .err()
        .unwrap();
    assert!(
        matches!(err, GpuError::IndexMemory(GpuManagerError::InvalidConfig(_))),
        "{err:?}"
    );
    assert!(rig.sub.index_memory(& rig.id).is_none());
    rig.sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .unwrap();
}

use crate::f::gpu_error::GpuError;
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
use std::cmp::PartialEq;
use std::sync::Arc;

#[test]
fn an_index_can_be_attached_only_once() {
    let rig = index_rigIndex();
    rig.sub.activate().unwrap();
    rig.sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .unwrap();
    let err = rig
        .sub
        .attach_index(rig.id.clone(), Arc::clone(&rig.manager), index_specSubengine())
        .err()
        .unwrap();
    assert!(
        matches!(err, GpuError::AlreadyAttached(ref id) if * id == rig.id), "{err:?}"
    );
}

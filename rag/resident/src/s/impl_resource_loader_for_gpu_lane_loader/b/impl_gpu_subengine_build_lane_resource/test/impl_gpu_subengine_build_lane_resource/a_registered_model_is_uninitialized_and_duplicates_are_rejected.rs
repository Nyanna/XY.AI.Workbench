use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_rig::ModelRig;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_subengine::modelSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_rig_fn::model_rig;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::state::state;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn a_registered_model_is_uninitialized_and_duplicates_are_rejected() {
    let rig = model_rig();
    let m = modelSubengine("m");
    rig.sub.register_model(m.clone(), Arc::clone(&rig.desc)).unwrap();
    assert_eq!(state(& rig.sub, "gpu:0:m"), Some(ResourceState::Uninitialized));
    assert_eq!(rig.calls.load(Ordering::SeqCst), 0);
    let err = rig.sub.register_model(m.clone(), Arc::clone(&rig.desc)).unwrap_err();
    assert!(matches!(err, GpuError::AlreadyRegistered(ref id) if * id == m), "{err:?}");
    rig.sub.register_model(modelSubengine("n"), Arc::clone(&rig.desc)).unwrap();
    assert_eq!(state(& rig.sub, "gpu:0:n"), Some(ResourceState::Uninitialized));
}

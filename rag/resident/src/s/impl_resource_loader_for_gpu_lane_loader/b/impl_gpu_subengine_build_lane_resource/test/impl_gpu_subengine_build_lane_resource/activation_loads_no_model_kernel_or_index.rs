use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_rig::ModelRig;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_subengine::modelSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_rig_fn::model_rig;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn activation_loads_no_model_kernel_or_index() {
    let rig = model_rig();
    rig.sub.register_model(modelSubengine("m"), Arc::clone(&rig.desc)).unwrap();
    rig.sub.activate().unwrap();
    assert_eq!(rig.calls.load(Ordering::SeqCst), 0);
    assert!(! rig.sub.is_loaded(ResourceKind::Encoder, Some(& modelSubengine("m"))));
    assert!(! rig.sub.is_loaded(ResourceKind::Encoder, None));
    assert!(! rig.sub.is_loaded(ResourceKind::Scorer, None));
    assert!(! rig.sub.is_loaded(ResourceKind::Index, None));
}

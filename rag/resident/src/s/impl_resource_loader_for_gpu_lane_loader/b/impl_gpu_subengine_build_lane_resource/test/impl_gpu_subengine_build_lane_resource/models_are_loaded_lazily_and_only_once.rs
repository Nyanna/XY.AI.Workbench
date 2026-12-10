use crate::c::encoder::Encoder;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::hidden_subengine::HIDDENSubengine;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_rig::ModelRig;
use crate::a::resource_kind::ResourceKind;
use crate::a::resource_state::ResourceState;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_subengine::modelSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_rig_fn::model_rig;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::started_subengine::startedSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::state::state;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

#[test]
fn models_are_loaded_lazily_and_only_once() {
    let rig = model_rig();
    let m = modelSubengine("m");
    let now = Instant::now();
    assert!(
        matches!(rig.sub.request_model(& m, 1, now), Err(GpuError::UnknownModel(ref id))
        if * id == m)
    );
    rig.sub.register_model(m.clone(), Arc::clone(&rig.desc)).unwrap();
    let ticket = startedSubengine(&rig.sub, &m, now);
    assert_eq!(state(& rig.sub, "gpu:0:m"), Some(ResourceState::Loading));
    assert!(matches!(rig.sub.request_model(& m, 2, now).unwrap(), InitRequest::Loading));
    assert!(! rig.sub.is_loaded(ResourceKind::Encoder, Some(& m)));
    rig.sub.load_model(&m, ticket, now).unwrap();
    assert_eq!(rig.calls.load(Ordering::SeqCst), 1);
    assert_eq!(state(& rig.sub, "gpu:0:m"), Some(ResourceState::Ready));
    assert!(rig.sub.is_loaded(ResourceKind::Encoder, Some(& m)));
    assert!(rig.sub.is_loaded(ResourceKind::Encoder, None));
    assert!(! rig.sub.is_loaded(ResourceKind::Encoder, Some(& modelSubengine("other"))));
    let InitRequest::Ready(lease) = rig.sub.request_model(&m, 3, now).unwrap() else {
        panic!("not ready");
    };
    assert_eq!(lease.handle().encoder().output_dim(), HIDDENSubengine);
    assert_eq!(lease.handle().device_class(), DeviceClass::Gpu);
    assert_eq!(rig.calls.load(Ordering::SeqCst), 1);
}

use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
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
use std::clone::Clone;
use std::ops::Add;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

#[test]
fn expired_models_are_evicted_and_swapped_in_again() {
    let rig = model_rig();
    let m = modelSubengine("m");
    rig.sub.register_model(m.clone(), Arc::clone(&rig.desc)).unwrap();
    let t0 = Instant::now();
    let ticket = startedSubengine(&rig.sub, &m, t0);
    rig.sub.load_model(&m, ticket, t0).unwrap();
    assert!(rig.sub.evict_expired_models(t0 + Duration::from_secs(119)).is_empty());
    assert!(rig.sub.is_loaded(ResourceKind::Encoder, Some(& m)));
    let InitRequest::Ready(lease) = rig.sub.request_model(&m, 2, t0).unwrap() else {
        panic!("not ready");
    };
    assert!(rig.sub.evict_expired_models(t0 + Duration::from_secs(500)).is_empty());
    lease.release(t0 + Duration::from_secs(500));
    assert!(rig.sub.evict_expired_models(t0 + Duration::from_secs(600)).is_empty());
    let evicted = rig.sub.evict_expired_models(t0 + Duration::from_secs(621));
    assert_eq!(evicted, vec![m.clone()]);
    assert_eq!(state(& rig.sub, "gpu:0:m"), Some(ResourceState::Uninitialized));
    assert!(! rig.sub.is_loaded(ResourceKind::Encoder, Some(& m)));
    let again = startedSubengine(&rig.sub, &m, t0 + Duration::from_secs(700));
    rig.sub.load_model(&m, again, t0 + Duration::from_secs(700)).unwrap();
    assert_eq!(rig.calls.load(Ordering::SeqCst), 2);
}

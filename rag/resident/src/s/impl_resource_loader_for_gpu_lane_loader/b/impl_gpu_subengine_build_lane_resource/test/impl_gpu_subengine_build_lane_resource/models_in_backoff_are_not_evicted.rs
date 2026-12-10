use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::model_rig::ModelRig;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::test_dir_subengine::TestDirSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::descriptor_subengine::descriptorSubengine;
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
use std::time::Duration;
use std::time::Instant;

#[test]
fn models_in_backoff_are_not_evicted() {
    let rig = model_rig();
    let m = modelSubengine("broken");
    rig.sub
        .register_model(m.clone(), descriptorSubengine(&rig._dir, "no-such-architecture"))
        .unwrap();
    let t0 = Instant::now();
    let ticket = startedSubengine(&rig.sub, &m, t0);
    assert!(rig.sub.load_model(& m, ticket, t0).is_err());
    assert!(rig.sub.evict_expired_models(t0 + Duration::from_secs(10_000)).is_empty());
    assert_eq!(state(& rig.sub, "gpu:0:broken"), Some(ResourceState::Backoff));
}

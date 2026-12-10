use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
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
use std::option::Option::Some;
use std::time::Instant;

#[test]
fn a_failed_load_reports_the_cause_and_backs_off() {
    let rig = model_rig();
    let m = modelSubengine("broken");
    let broken = descriptorSubengine(&rig._dir, "no-such-architecture");
    rig.sub.register_model(m.clone(), broken).unwrap();
    let now = Instant::now();
    let ticket = startedSubengine(&rig.sub, &m, now);
    let err = rig.sub.load_model(&m, ticket, now).unwrap_err();
    assert!(matches!(err, GpuError::Lifecycle(LifecycleError::Failed(_))), "{err:?}");
    assert_eq!(state(& rig.sub, "gpu:0:broken"), Some(ResourceState::Backoff));
    assert!(
        matches!(rig.sub.request_model(& m, 2, now).unwrap(), InitRequest::Backoff { ..
        })
    );
    assert!(! rig.sub.is_loaded(ResourceKind::Encoder, Some(& m)));
}

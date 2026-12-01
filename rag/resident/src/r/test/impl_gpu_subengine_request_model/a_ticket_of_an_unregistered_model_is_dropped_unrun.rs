use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::model_rig::ModelRig;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::model_subengine::modelSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::model_rig_fn::model_rig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::started_subengine::startedSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::state::state;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

#[test]
fn a_ticket_of_an_unregistered_model_is_dropped_unrun() {
    let rig = model_rig();
    let m = modelSubengine("m");
    rig.sub.register_model(m.clone(), Arc::clone(&rig.desc)).unwrap();
    let now = Instant::now();
    let ticket = startedSubengine(&rig.sub, &m, now);
    let err = rig.sub.load_model(&modelSubengine("ghost"), ticket, now).unwrap_err();
    assert!(
        matches!(err, GpuError::UnknownModel(ref id) if * id == modelSubengine("ghost")),
        "{err:?}"
    );
    assert_eq!(rig.calls.load(Ordering::SeqCst), 0);
    assert_eq!(state(& rig.sub, "gpu:0:m"), Some(ResourceState::Uninitialized));
}

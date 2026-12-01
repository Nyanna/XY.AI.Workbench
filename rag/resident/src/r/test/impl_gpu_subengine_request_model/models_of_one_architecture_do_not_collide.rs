use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::model_rig::ModelRig;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::model_subengine::modelSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::model_rig_fn::model_rig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::started_subengine::startedSubengine;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Instant;

#[test]
fn models_of_one_architecture_do_not_collide() {
    let rig = model_rig();
    let (a, b) = (modelSubengine("a"), modelSubengine("b"));
    rig.sub.register_model(a.clone(), Arc::clone(&rig.desc)).unwrap();
    rig.sub.register_model(b.clone(), Arc::clone(&rig.desc)).unwrap();
    let now = Instant::now();
    let ticket = startedSubengine(&rig.sub, &a, now);
    rig.sub.load_model(&a, ticket, now).unwrap();
    assert!(rig.sub.is_loaded(ResourceKind::Encoder, Some(& a)));
    assert!(! rig.sub.is_loaded(ResourceKind::Encoder, Some(& b)));
    assert!(rig.sub.is_loaded(ResourceKind::Encoder, None));
}

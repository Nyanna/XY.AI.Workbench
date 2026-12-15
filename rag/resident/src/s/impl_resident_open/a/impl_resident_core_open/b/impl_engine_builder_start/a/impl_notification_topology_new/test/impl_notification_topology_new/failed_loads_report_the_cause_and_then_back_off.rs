use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::e::lane::Lane;
use crate::d::lease_resource::LeaseResource;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::model_id::ModelId;
use crate::d::model_setup::ModelSetup;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::missing_model_setup::missing_model_setup;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn failed_loads_report_the_cause_and_then_back_off() {
    let sub = sub();
    let model = ModelId::new("e5");
    sub.register_model(model.clone(), missing_model_setup()).unwrap();
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    assert!(matches!(ctx.encoder(& model), Err(CpuError::Load(_))));
    assert!(matches!(ctx.encoder(& model), Err(CpuError::Backoff { .. })));
    assert!(matches!(ctx.tokenizer(& model), Err(CpuError::Load(_))));
    assert!(matches!(ctx.tokenizer(& model), Err(CpuError::Backoff { .. })));
    assert!(! sub.is_loaded(ResourceKind::Encoder, Some(& model)));
    assert!(! sub.is_loaded(ResourceKind::Tokenizer, Some(& model)));
}

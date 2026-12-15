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
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::f::subengine::Subengine;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::missing_model_setup::missing_model_setup;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn register_model_loads_nothing_and_rejects_duplicates() {
    let sub = sub();
    let model = ModelId::new("e5");
    sub.register_model(model.clone(), missing_model_setup()).unwrap();
    assert!(
        matches!(sub.register_model(model.clone(), missing_model_setup()),
        Err(CpuError::AlreadyRegistered(ref m)) if * m == model)
    );
    assert_eq!(sub.encoders.state("enc:e5"), Some(ResourceState::Uninitialized));
    assert_eq!(sub.tokenizers.state("tok:e5"), Some(ResourceState::Uninitialized));
    assert!(! sub.is_loaded(ResourceKind::Encoder, Some(& model)));
    assert!(! sub.is_loaded(ResourceKind::Tokenizer, None));
    assert!(! sub.is_loaded(ResourceKind::Normalizer, Some(& model)));
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    assert!(
        matches!(ctx.encoder(& ModelId::new("other")), Err(CpuError::UnknownModel(_)))
    );
    assert!(
        matches!(ctx.tokenizer(& ModelId::new("other")), Err(CpuError::UnknownModel(_)))
    );
    assert!(
        matches!(ctx.preprocessor(& ModelId::new("other")),
        Err(CpuError::UnknownModel(_)))
    );
}

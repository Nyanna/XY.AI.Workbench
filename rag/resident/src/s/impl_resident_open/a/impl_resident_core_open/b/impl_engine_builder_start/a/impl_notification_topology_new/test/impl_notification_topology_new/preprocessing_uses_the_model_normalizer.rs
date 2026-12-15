use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::e::lane::Lane;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lowercaser::Lowercaser;
use crate::a::model_id::ModelId;
use crate::d::model_setup::ModelSetup;
use crate::a::normalize_error::NormalizeError;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_lane_cpu::cpu_laneCpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::missing_model_setup::missing_model_setup;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use std::borrow::Cow;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn preprocessing_uses_the_model_normalizer() {
    let sub = sub();
    let plain = ModelId::new("plain");
    let lower = ModelId::new("lower");
    sub.register_model(plain.clone(), missing_model_setup()).unwrap();
    let mut with_external = missing_model_setup();
    with_external.external_normalizer = Some(Arc::new(Lowercaser));
    sub.register_model(lower.clone(), with_external).unwrap();
    let lane = cpu_laneCpu();
    let ctx = CpuContext::new(&sub, &lane);
    assert!(matches!(ctx.preprocess(& plain, "Hello").unwrap(), Cow::Borrowed("Hello")));
    assert_eq!(ctx.preprocess(& lower, "Hello").unwrap(), "hello");
    assert_eq!(ctx.preprocessor(& lower).unwrap().apply("ABC").unwrap(), "abc");
    assert!(
        matches!(ctx.preprocess(& lower, "fail"), Err(CpuError::Normalize(ref m)) if m ==
        "rejected")
    );
    assert!(
        matches!(ctx.preprocess(& ModelId::new("x"), "t"),
        Err(CpuError::UnknownModel(_)))
    );
    assert!(sub.encoders.state("enc:lower").is_some());
    assert_eq!(sub.encoders.state("enc:plain"), Some(ResourceState::Uninitialized));
}

use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::a::pooling::Pooling;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::expect_err_model::expect_errModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model_fn::fixtureModel;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;

#[test]
fn builtin_bert_rejects_cls_pooling() {
    let fx = fixtureModel();
    let mut desc = fx.desc.clone();
    desc.pooling = Pooling::Cls;
    let e = expect_errModel(
        ModelRegistry::with_builtin().load_encoder(&desc, DeviceClass::Cpu),
    );
    match e {
        RegistryError::Load { architecture, reason } => {
            assert_eq!(architecture, "bert");
            assert!(reason.contains("Cls"));
        }
        other => panic!("unexpected {other:?}"),
    }
}

use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::test_dir_model::TestDirModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::expect_err_model::expect_errModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model_fn::fixtureModel;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::cmp::PartialEq;

#[test]
fn builtin_bert_reports_missing_weights() {
    let fx = fixtureModel();
    let mut desc = fx.desc.clone();
    desc.weight_paths = vec![fx._dir.0.join("absent.safetensors")];
    let e = expect_errModel(
        ModelRegistry::with_builtin().load_encoder(&desc, DeviceClass::Cpu),
    );
    assert!(
        matches!(e, RegistryError::Load { ref architecture, .. } if architecture ==
        "bert")
    );
}

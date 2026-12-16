use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::expect_err_model::expect_errModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model_fn::fixtureModel;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::string::ToString;

#[test]
fn unknown_architecture_names_the_id() {
    let fx = fixtureModel();
    let mut desc = fx.desc.clone();
    desc.architecture = "mystery".to_string();
    let e = expect_errModel(ModelRegistry::new().load_encoder(&desc, DeviceClass::Cpu));
    assert_eq!(e, RegistryError::UnsupportedArchitecture("mystery".to_string()));
    assert!(e.to_string().contains("mystery"));
}

use crate::c::encoder::Encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::hidden_model::HIDDENModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::custom_descriptor::custom_descriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model_fn::fixtureModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::registry_with_custom::registry_with_custom;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::option::Option::None;

#[test]
fn output_dimension_is_not_checked_against_the_descriptor() {
    let fx = fixtureModel();
    let (registry, _) = registry_with_custom(&fx, None);
    let mut desc = custom_descriptor(&fx);
    desc.dimension = HIDDENModel + 5;
    let loaded = registry.load_encoder(&desc, DeviceClass::Cpu).ok().unwrap();
    assert_eq!(loaded.encoder().output_dim(), HIDDENModel);
    assert_eq!(loaded.descriptor().dimension, HIDDENModel + 5);
}

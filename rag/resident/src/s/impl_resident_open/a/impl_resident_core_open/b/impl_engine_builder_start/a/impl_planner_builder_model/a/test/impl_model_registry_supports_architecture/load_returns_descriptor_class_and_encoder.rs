use crate::a::d_type_d::DTypeD;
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
use std::sync::atomic::Ordering;

#[test]
fn load_returns_descriptor_class_and_encoder() {
    let fx = fixtureModel();
    let (registry, calls) = registry_with_custom(&fx, None);
    let desc = custom_descriptor(&fx);
    let loaded = registry.load_encoder(&desc, DeviceClass::Cpu).ok().unwrap();
    assert_eq!(loaded.descriptor(), & desc);
    assert_eq!(loaded.device_class(), DeviceClass::Cpu);
    assert_eq!(loaded.encoder().output_dim(), HIDDENModel);
    assert_eq!(loaded.encoder().storage_dtype(), DTypeD::F32);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

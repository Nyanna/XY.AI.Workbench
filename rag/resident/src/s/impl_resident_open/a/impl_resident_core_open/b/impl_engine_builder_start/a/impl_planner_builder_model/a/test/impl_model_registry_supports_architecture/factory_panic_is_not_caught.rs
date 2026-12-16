use crate::c::encoder::Encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::custom_descriptor::custom_descriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model_fn::fixtureModel;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::device_kind::DeviceKind::Cpu;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

#[test]
fn factory_panic_is_not_caught() {
    let mut registry = ModelRegistry::new();
    let boom = |_: &ModelDescriptor, _: DeviceClass| -> Result<Encoder, String> {
        panic!("boom")
    };
    registry.register_architecture("custom", Arc::new(boom));
    let fx = fixtureModel();
    let desc = custom_descriptor(&fx);
    let outcome = catch_unwind(
        AssertUnwindSafe(|| registry.load_encoder(&desc, Cpu).is_ok()),
    );
    assert!(outcome.is_err());
}

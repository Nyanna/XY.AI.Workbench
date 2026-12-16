use crate::e::encoder_resource::EncoderResource;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::a::resource_loader::ResourceLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::custom_descriptor::custom_descriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model_fn::fixtureModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::registry_with_custom::registry_with_custom;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn loader_maps_errors_to_display_text() {
    let fx = fixtureModel();
    let (registry, _) = registry_with_custom(&fx, Some("defekt"));
    let resource = Arc::new(registry)
        .encoder_resource(Arc::new(custom_descriptor(&fx)), DeviceClass::Cpu);
    assert_eq!(
        resource.loader.load().err().unwrap(),
        "Encoder-Laden fehlgeschlagen (custom): defekt"
    );
}

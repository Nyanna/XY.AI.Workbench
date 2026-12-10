use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::a::resource_loader::ResourceLoader;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::custom_descriptor::custom_descriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::registry_with_custom::registry_with_custom;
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

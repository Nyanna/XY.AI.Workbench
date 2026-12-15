use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::a::resource_loader::ResourceLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::convert::Into;
use std::string::ToString;
use std::sync::Arc;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn resource_for_unknown_architecture_fails_only_on_load() {
    let registry = Arc::new(ModelRegistry::new());
    let fx = fixtureModel();
    let mut desc = fx.desc.clone();
    desc.architecture = "ghost".to_string();
    let resource = registry.encoder_resource(Arc::new(desc), CpuKind);
    assert_eq!(resource.key, "ghost:cpu");
    let err = resource.loader.load().err().unwrap();
    assert_eq!(err, RegistryError::UnsupportedArchitecture("ghost".into()).to_string());
}

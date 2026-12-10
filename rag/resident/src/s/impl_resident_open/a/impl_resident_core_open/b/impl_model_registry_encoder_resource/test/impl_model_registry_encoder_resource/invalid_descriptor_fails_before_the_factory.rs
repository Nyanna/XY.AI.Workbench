#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::custom_descriptor::custom_descriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::expect_err_model::expect_errModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::registry_with_custom::registry_with_custom;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::option::Option::None;
use std::sync::atomic::Ordering;

#[test]
fn invalid_descriptor_fails_before_the_factory() {
    let fx = fixtureModel();
    let (registry, calls) = registry_with_custom(&fx, None);
    let mut desc = custom_descriptor(&fx);
    desc.dimension = 0;
    let expected = desc.validate().err().unwrap();
    let e = expect_errModel(registry.load_encoder(&desc, DeviceClass::Cpu));
    assert_eq!(e, RegistryError::Config(expected));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

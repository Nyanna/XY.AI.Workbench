#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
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
use std::convert::Into;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn factory_error_becomes_load_error() {
    let fx = fixtureModel();
    let (registry, calls) = registry_with_custom(&fx, Some("kein Speicher"));
    let e = expect_errModel(registry.load_encoder(&custom_descriptor(&fx), DeviceClass::Cpu));
    assert_eq!(
        e, RegistryError::Load { architecture : "custom".into(), reason : "kein Speicher"
        .into() }
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

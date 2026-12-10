use crate::a::d_type::DType;
use crate::c::encoder::Encoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::hidden_model::HIDDENModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::custom_descriptor::custom_descriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::registry_with_custom::registry_with_custom;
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
    assert_eq!(loaded.encoder().storage_dtype(), DType::F32);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

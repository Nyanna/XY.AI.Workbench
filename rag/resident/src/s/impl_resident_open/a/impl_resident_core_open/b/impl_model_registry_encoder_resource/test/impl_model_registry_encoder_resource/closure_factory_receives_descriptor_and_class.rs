use crate::c::encoder::Encoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::build_bert_encoder::build_bert_encoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::custom_descriptor::custom_descriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::ops::Deref;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn closure_factory_receives_descriptor_and_class() {
    let fx = fixtureModel();
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let source = fx.desc.clone();
    let log = Arc::clone(&seen);
    let closure = move |d: &ModelDescriptor, c: DeviceClass| -> Result<Encoder, String> {
        log.lock().unwrap().push((d.architecture.clone(), c));
        build_bert_encoder(&source, c)
    };
    let mut registry = ModelRegistry::new();
    registry.register_architecture("custom", Arc::new(closure));
    assert!(registry.load_encoder(& custom_descriptor(& fx), DeviceClass::Cpu).is_ok());
    assert_eq!(* seen.lock().unwrap(), vec![("custom".to_string(), DeviceClass::Cpu)]);
}

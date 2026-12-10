#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::counting_factory::CountingFactory;
use crate::d::encoder_factory::EncoderFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::counting_model::countingModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
use std::clone::Clone;
use std::convert::From;
use std::option::Option::None;
use std::string::String;
use std::sync::Arc;

#[test]
fn registration_returns_replaced_factory() {
    let fx = fixtureModel();
    let (first, _) = countingModel(&fx, None);
    let (second, _) = countingModel(&fx, None);
    let first: Arc<dyn EncoderFactory> = first;
    let second: Arc<dyn EncoderFactory> = second;
    let mut registry = ModelRegistry::new();
    assert!(registry.register_architecture("custom", Arc::clone(& first)).is_none());
    let replaced = registry
        .register_architecture(String::from("custom"), second)
        .unwrap();
    assert!(Arc::ptr_eq(& replaced, & first));
    assert_eq!(registry.architectures().len(), 1);
}

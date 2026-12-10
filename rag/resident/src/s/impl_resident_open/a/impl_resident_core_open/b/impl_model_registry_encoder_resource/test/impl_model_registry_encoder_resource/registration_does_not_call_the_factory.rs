#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::registry_with_custom::registry_with_custom;
use std::option::Option::None;
use std::sync::atomic::Ordering;

#[test]
fn registration_does_not_call_the_factory() {
    let fx = fixtureModel();
    let (registry, calls) = registry_with_custom(&fx, None);
    assert!(registry.supports_architecture("custom"));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

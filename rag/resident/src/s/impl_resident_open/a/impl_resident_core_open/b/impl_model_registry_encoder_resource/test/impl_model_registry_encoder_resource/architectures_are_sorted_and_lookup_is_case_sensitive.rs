#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::counting_factory::CountingFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::counting_model::countingModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
use std::option::Option::None;

#[test]
fn architectures_are_sorted_and_lookup_is_case_sensitive() {
    let fx = fixtureModel();
    let mut registry = ModelRegistry::new();
    for id in ["zeta", "alpha", "Mid"] {
        registry.register_architecture(id, countingModel(&fx, None).0);
    }
    assert_eq!(registry.architectures(), vec!["Mid", "alpha", "zeta"]);
    assert!(registry.supports_architecture("alpha"));
    assert!(! registry.supports_architecture("Alpha"));
    assert!(! registry.supports_architecture(""));
}

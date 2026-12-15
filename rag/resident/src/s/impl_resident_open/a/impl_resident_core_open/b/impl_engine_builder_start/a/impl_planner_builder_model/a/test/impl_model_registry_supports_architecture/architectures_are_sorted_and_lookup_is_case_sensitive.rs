use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::counting_factory::CountingFactory;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::counting_model::countingModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model_fn::fixtureModel;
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

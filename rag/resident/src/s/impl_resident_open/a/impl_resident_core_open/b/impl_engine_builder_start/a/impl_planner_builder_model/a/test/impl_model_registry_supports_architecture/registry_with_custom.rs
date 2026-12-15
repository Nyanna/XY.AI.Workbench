use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::counting_factory::CountingFactory;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::fixture_model::FixtureModel;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_model::a::impl_model_registry_supports_architecture::tests::counting_model::countingModel;
use std::option::Option;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) fn registry_with_custom(
    fx: &FixtureModel,
    fail: Option<&str>,
) -> (ModelRegistry, Arc<AtomicUsize>) {
    let (factory, calls) = countingModel(fx, fail);
    let mut registry = ModelRegistry::new();
    registry.register_architecture("custom", factory);
    (registry, calls)
}

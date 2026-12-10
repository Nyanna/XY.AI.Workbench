#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::counting_factory::CountingFactory;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::counting_model::countingModel;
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

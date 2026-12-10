use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::a::encoder_init_cost::ENCODER_INIT_COST;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::custom_descriptor::custom_descriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::a::encoder_key::encoder_key;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::registry_with_custom::registry_with_custom;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn resource_carries_key_cost_and_loads_nothing() {
    let fx = fixtureModel();
    let (registry, calls) = registry_with_custom(&fx, None);
    let registry = Arc::new(registry);
    let desc = Arc::new(custom_descriptor(&fx));
    let resource = registry.encoder_resource(Arc::clone(&desc), DeviceClass::Gpu);
    assert_eq!(resource.key, "custom:gpu");
    assert_eq!(resource.key, encoder_key(& desc.architecture, DeviceClass::Gpu));
    assert_eq!(resource.init_cost, ENCODER_INIT_COST);
    assert_eq!(resource.init_cost, 100);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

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
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn concurrent_loads_are_not_serialized_or_shared() {
    let fx = fixtureModel();
    let (registry, calls) = registry_with_custom(&fx, None);
    let registry = Arc::new(registry);
    let desc = Arc::new(custom_descriptor(&fx));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let registry = Arc::clone(&registry);
            let desc = Arc::clone(&desc);
            std::thread::spawn(move || {
                registry
                    .load_encoder(&desc, DeviceClass::Cpu)
                    .ok()
                    .unwrap()
                    .encoder()
                    .output_dim()
            })
        })
        .collect();
    for h in handles {
        assert_eq!(h.join().unwrap(), HIDDENModel);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 4);
}

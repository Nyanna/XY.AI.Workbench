use crate::c::encoder::Encoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::memory_class::MemoryClass;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::custom_descriptor::custom_descriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::lifecycle_model::lifecycleModel;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::time::Instant;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::memory_class::MemoryClass::Ram;
use crate::e::init_request::InitRequest::Started;

#[test]
fn loader_panic_is_caught_by_the_ticket() {
    let mut registry = ModelRegistry::new();
    let boom = |_: &ModelDescriptor, _: DeviceClass| -> Result<Encoder, String> {
        panic!("boom")
    };
    registry.register_architecture("custom", Arc::new(boom));
    let fx = fixtureModel();
    let resource = Arc::new(registry)
        .encoder_resource(Arc::new(custom_descriptor(&fx)), CpuKind);
    let lifecycle = lifecycleModel();
    lifecycle.register(resource.key.clone(), Ram, resource.loader).unwrap();
    let now = Instant::now();
    match lifecycle.request_init(&resource.key, 1, now) {
        Started(ticket) => assert!(ticket.run(now).is_err()),
        _ => panic!("expected a load ticket"),
    }
    assert_eq!(lifecycle.state(& resource.key), Some(ResourceState::Backoff));
}

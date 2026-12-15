use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model::FixtureModel;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::memory_class::MemoryClass;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::d::resource_registry::ResourceRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::custom_descriptor::custom_descriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::fixture_model_fn::fixtureModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::lifecycle_model::lifecycleModel;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::impl_model_registry_encoder_resource::tests::registry_with_custom::registry_with_custom;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::convert::AsRef;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::memory_class::MemoryClass::Ram;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;

#[test]
fn resource_loads_through_the_lifecycle_registry() {
    let fx = fixtureModel();
    let (registry, calls) = registry_with_custom(&fx, None);
    let desc = Arc::new(custom_descriptor(&fx));
    let resource = Arc::new(registry)
        .encoder_resource(Arc::clone(&desc), CpuKind);
    let lifecycle = lifecycleModel();
    lifecycle.register(resource.key.clone(), Ram, resource.loader).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let now = Instant::now();
    match lifecycle.request_init(&resource.key, 1, now) {
        Started(ticket) => ticket.run(now).unwrap(),
        _ => panic!("expected a load ticket"),
    }
    match lifecycle.request_init(&resource.key, 2, now) {
        Ready(lease) => {
            assert_eq!(lease.handle().descriptor(), desc.as_ref());
            assert_eq!(lease.handle().device_class(), DeviceClass::CpuKind);
        }
        _ => panic!("expected a ready resource"),
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

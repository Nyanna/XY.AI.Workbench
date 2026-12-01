#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::vram_ttl::VRAM_TTL;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::config_resource::configResource;
use std::convert::Into;
use std::mem::drop;
use std::ops::Add;
use std::ops::Mul;
use std::option::Option::Some;
use std::time::Instant;

#[test]
fn loading_and_backoff_are_never_evicted() {
    let registry = ResourceRegistry::new(configResource());
    registry.register("loading".into(), MemoryClass::Ram, CountingLoader::ok()).unwrap();
    registry.register("backoff".into(), MemoryClass::Ram, CountingLoader::ok()).unwrap();
    let t0 = Instant::now();
    let ticket = match registry.request_init("loading", 1, t0) {
        InitRequest::Started(ticket) => ticket,
        _ => panic!("expected Started"),
    };
    registry.report_failure("backoff", 2, "x", t0).unwrap();
    assert!(registry.evict_expired(t0 + VRAM_TTL * 10).is_empty());
    assert_eq!(registry.state("loading"), Some(ResourceState::Loading));
    assert_eq!(registry.state("backoff"), Some(ResourceState::Backoff));
    drop(ticket);
}

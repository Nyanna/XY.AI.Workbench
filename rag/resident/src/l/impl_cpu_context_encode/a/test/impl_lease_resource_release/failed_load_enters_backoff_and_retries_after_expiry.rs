#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::backoff::BACKOFF;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::clone::Clone;
use std::convert::Into;
use std::mem::drop;
use std::ops::Add;
use std::ops::Sub;
use std::option::Option::Some;
use std::result::Result::Err;
use std::time::Duration;
use std::time::Instant;

#[test]
fn failed_load_enters_backoff_and_retries_after_expiry() {
    let loader = CountingLoader::failing("disk gone");
    let registry = registry_with("m", MemoryClass::Ram, loader.clone());
    let t0 = Instant::now();
    let result = match registry.request_init("m", 1, t0) {
        InitRequest::Started(ticket) => ticket.run(t0),
        _ => panic!("expected Started"),
    };
    assert_eq!(result, Err(LifecycleError::Failed("disk gone".into())));
    assert_eq!(registry.state("m"), Some(ResourceState::Backoff));
    assert!(registry.is_available("m"));
    match registry.request_init("m", 2, t0 + BACKOFF - Duration::from_millis(1)) {
        InitRequest::Backoff { until } => assert_eq!(until, t0 + BACKOFF),
        _ => panic!("expected Backoff"),
    }
    assert_eq!(loader.calls(), 1);
    match registry.request_init("m", 3, t0 + BACKOFF) {
        InitRequest::Started(ticket) => {
            assert_eq!(registry.state("m"), Some(ResourceState::Loading));
            drop(ticket);
        }
        _ => panic!("expected Started after backoff"),
    }
}

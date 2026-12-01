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
use std::option::Option::Some;
use std::result::Result::Err;
use std::time::Instant;

#[test]
fn loader_panic_is_treated_as_error() {
    let loader = CountingLoader::panicking();
    let registry = registry_with("m", MemoryClass::Ram, loader);
    let now = Instant::now();
    let result = match registry.request_init("m", 1, now) {
        InitRequest::Started(ticket) => ticket.run(now),
        _ => panic!("expected Started"),
    };
    match result {
        Err(LifecycleError::Failed(message)) => assert!(message.contains("boom")),
        other => panic!("unexpected result {other:?}"),
    }
    assert_eq!(registry.state("m"), Some(ResourceState::Backoff));
}

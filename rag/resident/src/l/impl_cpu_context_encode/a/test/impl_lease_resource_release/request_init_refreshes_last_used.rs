#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::a::memory_class::MemoryClass;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::ram_ttl::RAM_TTL;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::load::load;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::mem::drop;
use std::ops::Add;
use std::time::Duration;
use std::time::Instant;

#[test]
fn request_init_refreshes_last_used() {
    let registry = registry_with("m", MemoryClass::Ram, CountingLoader::ok());
    let t0 = Instant::now();
    load(&registry, "m", t0);
    let t1 = t0 + Duration::from_secs(8);
    drop(registry.request_init("m", 1, t1));
    assert!(registry.evict_expired(t0 + RAM_TTL).is_empty());
    assert_eq!(registry.evict_expired(t1 + RAM_TTL).len(), 1);
}

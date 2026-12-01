#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::a::memory_class::MemoryClass;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::ram_ttl::RAM_TTL;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::load::load;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::registry_with::registry_with;
use std::clone::Clone;
use std::ops::Add;
use std::time::Instant;

#[test]
fn evicted_resource_reloads_on_next_request() {
    let loader = CountingLoader::ok();
    let registry = registry_with("m", MemoryClass::Ram, loader.clone());
    let t0 = Instant::now();
    load(&registry, "m", t0);
    registry.evict_expired(t0 + RAM_TTL);
    load(&registry, "m", t0 + RAM_TTL);
    assert_eq!(loader.calls(), 2);
    assert!(registry.is_loaded("m"));
}

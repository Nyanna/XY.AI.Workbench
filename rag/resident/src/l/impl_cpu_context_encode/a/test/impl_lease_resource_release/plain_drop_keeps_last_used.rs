#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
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
use std::string::ToString;
use std::time::Instant;

#[test]
fn plain_drop_keeps_last_used() {
    let registry = registry_with("m", MemoryClass::Ram, CountingLoader::ok());
    let t0 = Instant::now();
    load(&registry, "m", t0);
    let lease = match registry.request_init("m", 1, t0) {
        InitRequest::Ready(lease) => lease,
        _ => panic!("expected Ready"),
    };
    drop(lease);
    assert_eq!(registry.evict_expired(t0 + RAM_TTL), vec!["m".to_string()]);
}

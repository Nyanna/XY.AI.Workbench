use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::a::memory_class::MemoryClass;
use crate::g::impl_resource_registry_is_loaded::tests::ram_ttl::RAM_TTL;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::impl_resource_registry_is_loaded::tests::load::load;
use crate::g::impl_resource_registry_is_loaded::tests::registry_with::registry_with;
use std::mem::drop;
use std::ops::Add;
use std::string::ToString;
use std::time::Instant;
use crate::a::memory_class::MemoryClass::Ram;
use crate::e::init_request::InitRequest::Ready;

#[test]
fn plain_drop_keeps_last_used() {
    let registry = registry_with("m", Ram, CountingLoader::ok());
    let t0 = Instant::now();
    load(&registry, "m", t0);
    let lease = match registry.request_init("m", 1, t0) {
        Ready(lease) => lease,
        _ => panic!("expected Ready"),
    };
    drop(lease);
    assert_eq!(registry.evict_expired(t0 + RAM_TTL), vec!["m".to_string()]);
}

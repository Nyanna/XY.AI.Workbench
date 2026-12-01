#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::counting_loader::CountingLoader;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::ram_ttl::RAM_TTL;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::vram_ttl::VRAM_TTL;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::config_resource::configResource;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::load::load;
use std::convert::Into;
use std::ops::Add;
use std::ops::Sub;
use std::option::Option::Some;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;

#[test]
fn eviction_respects_ttl_per_class() {
    let registry = ResourceRegistry::new(configResource());
    registry.register("ram".into(), MemoryClass::Ram, CountingLoader::ok()).unwrap();
    registry.register("vram".into(), MemoryClass::Vram, CountingLoader::ok()).unwrap();
    let t0 = Instant::now();
    load(&registry, "ram", t0);
    load(&registry, "vram", t0);
    assert!(registry.evict_expired(t0 + RAM_TTL - Duration::from_millis(1)).is_empty());
    assert_eq!(registry.evict_expired(t0 + RAM_TTL), vec!["ram".to_string()]);
    assert_eq!(registry.state("ram"), Some(ResourceState::Uninitialized));
    assert!(registry.is_available("ram"));
    assert!(registry.is_loaded("vram"));
    assert!(registry.evict_expired(t0 + RAM_TTL).is_empty());
    assert_eq!(registry.evict_expired(t0 + VRAM_TTL), vec!["vram".to_string()]);
}

use crate::g::impl_resource_registry_is_loaded::tests::counting_loader::CountingLoader;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::g::impl_resource_registry_is_loaded::tests::ram_ttl::RAM_TTL;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::g::impl_resource_registry_is_loaded::tests::vram_ttl::VRAM_TTL;
use crate::g::impl_resource_registry_is_loaded::tests::config_resource::configResource;
use crate::g::impl_resource_registry_is_loaded::tests::load::load;
use std::convert::Into;
use std::ops::Add;
use std::ops::Sub;
use std::option::Option::Some;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;
use crate::a::memory_class::MemoryClass::Ram;
use crate::a::memory_class::MemoryClass::Vram;

#[test]
fn eviction_respects_ttl_per_class() {
    let registry = ResourceRegistry::new(configResource());
    registry.register("ram".into(), Ram, CountingLoader::ok()).unwrap();
    registry.register("vram".into(), Vram, CountingLoader::ok()).unwrap();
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

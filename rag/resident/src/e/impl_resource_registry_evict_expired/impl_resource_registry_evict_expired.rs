use crate::b::inner_resource::InnerResource;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::a::memory_class::MemoryClass;
use crate::c::resource::Resource;
use crate::a::resource_key::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use log::debug;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::option::Option::None;
use std::sync::Arc;
use std::time::Instant;
use std::vec::Vec;
use crate::a::resource_state::ResourceState::Ready;
use crate::a::resource_state::ResourceState::Uninitialized;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    /// End-of-iteration eviction. Returns the evicted keys.
    pub(crate) fn evict_expired(&self, now: Instant) -> Vec<ResourceKey> {
        let candidates: Vec<Arc<Resource<H>>> = self
            .resources
            .lock()
            .values()
            .cloned()
            .collect();
        let mut evicted = Vec::new();
        for resource in candidates {
            let ttl = self.config.ttl(resource.class);
            let dropped = {
                let mut inner = resource.inner.lock();
                let expired = inner.state == Ready && inner.in_use == 0
                    && inner
                        .last_used
                        .map(|last| now.saturating_duration_since(last) >= ttl)
                        .unwrap_or(false);
                if !expired {
                    continue;
                }
                inner.state = Uninitialized;
                inner.last_used = None;
                inner.handle.take()
            };
            drop(dropped);
            debug!("resource {}: evicted after ttl {:?}", resource.key, ttl);
            evicted.push(resource.key.clone());
        }
        evicted.sort();
        evicted
    }
}

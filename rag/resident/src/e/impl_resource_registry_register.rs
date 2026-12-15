use crate::b::inner_resource::InnerResource;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::memory_class::MemoryClass;
use crate::c::resource::Resource;
use crate::a::resource_key::ResourceKey;
use crate::a::resource_loader::ResourceLoader;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use parking_lot::Mutex;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::a::resource_state::ResourceState::Uninitialized;
use crate::b::lifecycle_error::LifecycleError::AlreadyRegistered;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    /// Registers an enabled resource in state Uninitialized (nothing is loaded).
    pub(crate) fn register(
        &self,
        key: ResourceKey,
        class: MemoryClass,
        loader: Arc<dyn ResourceLoader<H>>,
    ) -> Result<(), LifecycleError> {
        let mut resources = self.resources.lock();
        if resources.contains_key(&key) {
            return Err(AlreadyRegistered(key));
        }
        let resource = Arc::new(Resource {
            key: key.clone(),
            class,
            backoff: self.config.backoff,
            loader,
            inner: Mutex::new(InnerResource {
                enabled: true,
                state: Uninitialized,
                handle: None,
                backoff_until: None,
                last_used: None,
                in_use: 0,
                epoch: 0,
            }),
        });
        resources.insert(key, resource);
        Ok(())
    }
}

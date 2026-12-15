use crate::a::lifecycle_config::LifecycleConfig;
use crate::c::resource_struct::Resource;
use crate::d::resource_registry::ResourceRegistry;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::marker::Send;
use std::marker::Sync;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    pub(crate) fn new(config: LifecycleConfig) -> Self {
        Self {
            config,
            resources: Mutex::new(HashMap::new()),
        }
    }
}

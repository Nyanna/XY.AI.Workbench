use crate::a::lifecycle_config::LifecycleConfig;
use crate::c::resource::Resource;
use crate::a::resource_key_type::ResourceKey;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) struct ResourceRegistry<H> {
    pub(crate) config: LifecycleConfig,
    pub(crate) resources: Mutex<HashMap<ResourceKey, Arc<Resource<H>>>>,
}

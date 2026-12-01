use crate::b::inner_resource::InnerResource;
use crate::a::memory_class::MemoryClass;
use crate::a::resource_key_type::ResourceKey;
use crate::a::resource_loader::ResourceLoader;
use parking_lot::Mutex;
use std::sync::Arc;
use std::time::Duration;

pub(crate) struct Resource<H> {
    pub(crate) key: ResourceKey,
    pub(crate) class: MemoryClass,
    pub(crate) backoff: Duration,
    pub(crate) loader: Arc<dyn ResourceLoader<H>>,
    pub(crate) inner: Mutex<InnerResource<H>>,
}

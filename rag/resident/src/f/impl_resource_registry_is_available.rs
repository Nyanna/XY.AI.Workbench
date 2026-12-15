use crate::b::inner_resource::InnerResource;
use crate::c::resource_struct::Resource;
use crate::d::resource_registry::ResourceRegistry;
use std::marker::Send;
use std::marker::Sync;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    pub(crate) fn is_available(&self, key: &str) -> bool {
        self.find(key).map(|resource| resource.inner.lock().enabled).unwrap_or(false)
    }
}

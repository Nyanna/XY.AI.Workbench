use crate::b::inner_resource::InnerResource;
use crate::c::resource_struct::Resource;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    pub(crate) fn state(&self, key: &str) -> Option<ResourceState> {
        self.find(key).map(|resource| resource.inner.lock().state)
    }
}

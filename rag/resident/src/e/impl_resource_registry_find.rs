use crate::c::resource_struct::Resource;
use crate::d::resource_registry::ResourceRegistry;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::sync::Arc;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    pub(crate) fn find(&self, key: &str) -> Option<Arc<Resource<H>>> {
        self.resources.lock().get(key).cloned()
    }
}

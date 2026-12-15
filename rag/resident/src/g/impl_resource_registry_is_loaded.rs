use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use std::cmp::PartialEq;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use crate::a::resource_state::ResourceState::Ready;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    pub(crate) fn is_loaded(&self, key: &str) -> bool {
        self.state(key) == Some(Ready)
    }
}

#[cfg(test)]
#[path = "test/impl_resource_registry_is_loaded.rs"]
mod tests;

use crate::b::inner_resource::InnerResource;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use crate::a::resource_state::ResourceState::Loading;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    pub(crate) fn begin_load(inner: &mut InnerResource<H>) -> u64 {
        inner.state = Loading;
        inner.backoff_until = None;
        inner.epoch += 1;
        inner.epoch
    }
}

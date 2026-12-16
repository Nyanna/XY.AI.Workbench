use crate::a::resource_key::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState::Ready;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;

pub(crate) fn any_ready<H: Send + Sync + 'static>(
    registry: &ResourceRegistry<H>,
    keys: &[ResourceKey],
) -> bool {
    keys.iter().any(|k| registry.state(k) == Some(Ready))
}

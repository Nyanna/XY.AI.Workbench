use crate::d::loaded_encoder::LoadedEncoder;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState::Ready;
use std::cmp::PartialEq;
use std::option::Option::Some;

pub(crate) fn model_ready(registry: &ResourceRegistry<LoadedEncoder>, key: &str) -> bool {
    registry.state(key) == Some(Ready)
}

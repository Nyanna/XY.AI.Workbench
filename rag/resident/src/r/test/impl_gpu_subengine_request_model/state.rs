use crate::p::gpu_subengine::GpuSubengine;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use std::option::Option;

pub(crate) fn state(sub: &GpuSubengine, key: &str) -> Option<ResourceState> {
    sub.encoders.state(key)
}

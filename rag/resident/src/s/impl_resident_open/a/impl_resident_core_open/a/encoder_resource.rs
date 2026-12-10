use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::resource_key::ResourceKey;
use crate::a::resource_loader::ResourceLoader;
use std::sync::Arc;

pub(crate) struct EncoderResource {
    pub(crate) key: ResourceKey,
    pub(crate) init_cost: u32,
    pub(crate) loader: Arc<dyn ResourceLoader<LoadedEncoder>>,
}

#[cfg(test)]
#[path = "test/encoder_resource.rs"]
mod tests;

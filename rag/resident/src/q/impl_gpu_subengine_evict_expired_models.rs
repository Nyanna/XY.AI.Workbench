use crate::p::gpu_subengine::GpuSubengine;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::time::Instant;
use std::vec::Vec;

impl GpuSubengine {
    /// End-of-iteration eviction of expired models (VRAM time to live).
    pub(crate) fn evict_expired_models(&self, now: Instant) -> Vec<ModelId> {
        let keys = self.encoders.evict_expired(now);
        let models = lock(&self.models);
        keys.iter()
            .filter_map(|key| {
                models.iter().find(|(_, k)| *k == key).map(|(model, _)| model.clone())
            })
            .collect()
    }
}

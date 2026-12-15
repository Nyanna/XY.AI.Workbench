use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::model_id::ModelId;
use crate::a::resource_key::ResourceKey;
use crate::a::lock::lock;
use std::clone::Clone;
use std::result::Result;
use crate::f::gpu_error::GpuError::UnknownModel;

impl GpuSubengine {
    pub(crate) fn model_key(&self, model: &ModelId) -> Result<ResourceKey, GpuError> {
        lock(&self.models)
            .get(model)
            .cloned()
            .ok_or_else(|| UnknownModel(model.clone()))
    }
}

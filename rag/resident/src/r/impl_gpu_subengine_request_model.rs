use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::init_request::InitRequest;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::d::resource_registry::ResourceRegistry;
use std::result::Result::Ok;
use std::result::Result;
use std::time::Instant;

impl GpuSubengine {
    /// Never blocks. A started load has to be run with `load_model`.
    pub(crate) fn request_model(
        &self,
        model: &ModelId,
        task_id: u64,
        now: Instant,
    ) -> Result<InitRequest<LoadedEncoder>, GpuError> {
        let key = self.model_key(model)?;
        Ok(self.encoders.request_init(&key, task_id, now))
    }
}

#[cfg(test)]
#[path = "test/impl_gpu_subengine_request_model.rs"]
mod tests;

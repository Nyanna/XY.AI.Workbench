use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::memory_class::MemoryClass;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::a::resource_key::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::lock::lock;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::a::device_kind::DeviceKind::GpuKind;
use crate::a::memory_class::MemoryClass::Vram;
use crate::f::gpu_error::GpuError::AlreadyRegistered;
use crate::f::gpu_error::GpuError::Lifecycle;

impl GpuSubengine {
    /// Registers the encoder of the model for VRAM residency. Loads nothing.
    pub(crate) fn register_model(
        &self,
        model: ModelId,
        descriptor: Arc<ModelDescriptor>,
    ) -> Result<(), GpuError> {
        let mut models = lock(&self.models);
        if models.contains_key(&model) {
            return Err(AlreadyRegistered(model));
        }
        let key: ResourceKey = format!("gpu:{}:{}", self.info.ordinal, model.as_str());
        let resource = self
            .shared
            .registry
            .encoder_resource(descriptor, GpuKind);
        self.encoders
            .register(key.clone(), Vram, resource.loader)
            .map_err(Lifecycle)?;
        models.insert(model, key);
        Ok(())
    }
}

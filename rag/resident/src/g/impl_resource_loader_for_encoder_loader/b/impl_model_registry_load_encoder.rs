use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError::Config;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError::Load;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError::UnsupportedArchitecture;
use crate::c::encoder::Encoder;
use crate::d::encoder_factory::EncoderFactory;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl ModelRegistry {
    pub(crate) fn load_encoder(
        &self,
        descriptor: &ModelDescriptor,
        class: DeviceClass,
    ) -> Result<LoadedEncoder, RegistryError> {
        descriptor.validate().map_err(Config)?;
        let factory = self
            .factories
            .get(&descriptor.architecture)
            .ok_or_else(|| UnsupportedArchitecture(
                descriptor.architecture.clone(),
            ))?;
        let encoder = factory
            .build(descriptor, class)
            .map_err(|reason| Load {
                architecture: descriptor.architecture.clone(),
                reason,
            })?;
        Ok(LoadedEncoder {
            descriptor: Arc::new(descriptor.clone()),
            class,
            encoder,
        })
    }
}

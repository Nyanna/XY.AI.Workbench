use crate::a::device_kind::DeviceKind;
use crate::f::encoder_loader::EncoderLoader;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::g::impl_resource_loader_for_encoder_loader::a::registry_error::RegistryError;
use crate::a::resource_loader::ResourceLoader;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl ResourceLoader<LoadedEncoder> for EncoderLoader {
    fn load(&self) -> Result<LoadedEncoder, String> {
        self.registry
            .load_encoder(&self.descriptor, self.class)
            .map_err(|e| e.to_string())
    }
}

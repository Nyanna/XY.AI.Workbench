use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::a::encoder_init_cost::ENCODER_INIT_COST;
use crate::f::encoder_loader::EncoderLoader;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_model_registry_encoder_resource::a::encoder_key::encoder_key;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::sync::Arc;

impl ModelRegistry {
    pub(crate) fn encoder_resource(
        self: &Arc<Self>,
        descriptor: Arc<ModelDescriptor>,
        class: DeviceClass,
    ) -> EncoderResource {
        EncoderResource {
            key: encoder_key(&descriptor.architecture, class),
            init_cost: ENCODER_INIT_COST,
            loader: Arc::new(EncoderLoader {
                registry: Arc::clone(self),
                descriptor,
                class,
            }),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_model_registry_encoder_resource.rs"]
mod tests;

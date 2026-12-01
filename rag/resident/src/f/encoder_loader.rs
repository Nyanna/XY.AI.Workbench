use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::sync::Arc;

pub(crate) struct EncoderLoader {
    pub(crate) registry: Arc<ModelRegistry>,
    pub(crate) descriptor: Arc<ModelDescriptor>,
    pub(crate) class: DeviceClass,
}

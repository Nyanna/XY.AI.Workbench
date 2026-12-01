use crate::c::encoder::Encoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::sync::Arc;

/// Resource handle of `ResourceRegistry<LoadedEncoder>`. Dropping it releases the weights.
pub(crate) struct LoadedEncoder {
    pub(crate) descriptor: Arc<ModelDescriptor>,
    pub(crate) class: DeviceClass,
    pub(crate) encoder: Encoder,
}

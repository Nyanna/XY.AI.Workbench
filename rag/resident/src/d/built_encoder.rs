use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::projection::Projection;
use crate::b::transformer_model::TransformerModel;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::option::Option;
use std::sync::Arc;

/// Assembled encoder plus tracing metadata. Immutable.
pub(crate) struct BuiltEncoder {
    pub(crate) encoder: Encoder,
    pub(crate) model: Arc<TransformerModel>,
    pub(crate) projection: Option<Arc<Projection>>,
    pub(crate) device_class: DeviceClass,
    pub(crate) compute_dtype: DTypeD,
    pub(crate) multi_vector: bool,
}

#[cfg(test)]
#[path = "test/built_encoder.rs"]
mod tests;

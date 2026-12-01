use crate::c::encoder::Encoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::string::String;

/// Builds an encoder for one architecture. Blocks until the weights are ready.
pub(crate) trait EncoderFactory: Send + Sync {
    fn build(
        &self,
        descriptor: &ModelDescriptor,
        class: DeviceClass,
    ) -> Result<Encoder, String>;
}

use crate::c::encoder::Encoder;
use crate::d::encoder_factory::EncoderFactory;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result;
use std::string::String;

impl<F> EncoderFactory for F
where
    F: Fn(&ModelDescriptor, DeviceClass) -> Result<Encoder, String> + Send + Sync, {
    fn build(
        &self,
        descriptor: &ModelDescriptor,
        class: DeviceClass,
    ) -> Result<Encoder, String> {
        self(descriptor, class)
    }
}

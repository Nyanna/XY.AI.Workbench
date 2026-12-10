use crate::d::built_encoder::BuiltEncoder;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::result::Result;
use std::string::String;
use std::string::ToString;

pub(crate) fn build_bert_encoder(
    descriptor: &ModelDescriptor,
    class: DeviceClass,
) -> Result<Encoder, String> {
    build_encoder(descriptor, class)
        .map(BuiltEncoder::into_encoder)
        .map_err(|e| e.to_string())
}

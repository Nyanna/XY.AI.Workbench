use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::device_kind::DeviceKind::CpuKind;

pub(crate) fn expect_errEncoder(fx: &FixtureEncoder) -> EncoderBuildError {
    match build_encoder(&fx.desc, CpuKind) {
        Ok(_) => panic!("build unexpectedly succeeded"),
        Err(e) => e,
    }
}

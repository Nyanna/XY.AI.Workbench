use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::result::Result::Err;
use std::result::Result::Ok;

pub(crate) fn expect_errEncoder(fx: &FixtureEncoder) -> EncoderBuildError {
    match build_encoder(&fx.desc, DeviceClass::Cpu) {
        Ok(_) => panic!("build unexpectedly succeeded"),
        Err(e) => e,
    }
}

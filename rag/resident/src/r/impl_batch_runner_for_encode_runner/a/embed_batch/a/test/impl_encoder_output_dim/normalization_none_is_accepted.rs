use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use crate::a::normalization::Normalization::None;

#[test]
fn normalization_none_is_accepted() {
    let mut fx = plainEncoder();
    fx.desc.normalization = None;
    assert!(build_encoder(& fx.desc, DeviceClass::Cpu).is_ok());
}

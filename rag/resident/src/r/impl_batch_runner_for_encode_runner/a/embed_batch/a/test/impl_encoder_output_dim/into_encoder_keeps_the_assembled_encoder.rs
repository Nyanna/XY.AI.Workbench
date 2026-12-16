use crate::d::built_encoder::BuiltEncoder;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use crate::a::device_kind::DeviceKind::Cpu;

#[test]
fn into_encoder_keeps_the_assembled_encoder() {
    let fx = plainEncoder();
    let encoder = build_encoder(&fx.desc, Cpu).unwrap().into_encoder();
    assert_eq!(encoder.output_dim(), fx.desc.dimension);
    assert_eq!(encoder.storage_dtype(), DTypeD::F32);
}

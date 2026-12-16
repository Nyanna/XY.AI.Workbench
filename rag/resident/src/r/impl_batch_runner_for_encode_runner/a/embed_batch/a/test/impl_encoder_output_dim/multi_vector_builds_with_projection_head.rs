use crate::d::built_encoder::BuiltEncoder;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::multi_vector_config::MultiVectorConfig;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::proj_out::PROJ_OUT;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::multi_vector::multi_vector;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use crate::a::device_kind::DeviceKind::Cpu;
use std::option::Option::Some;

#[test]
fn multi_vector_builds_with_projection_head() {
    let mut fx = with_projection();
    fx.desc.multi_vector = Some(multi_vector(PROJ_OUT));
    let built = build_encoder(&fx.desc, Cpu).unwrap();
    assert!(built.is_multi_vector());
    assert_eq!(built.encoder().output_dim(), PROJ_OUT);
}

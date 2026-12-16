use crate::d::built_encoder::BuiltEncoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::projection::Projection;
use crate::b::transformer_model::TransformerModel;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use crate::a::device_kind::DeviceKind::Cpu;
use std::sync::Arc;

#[test]
fn built_encoder_shares_model_and_projection_with_encoder() {
    let fx = with_projection();
    let built = build_encoder(&fx.desc, Cpu).unwrap();
    assert!(Arc::strong_count(built.model()) >= 2);
    assert!(Arc::strong_count(built.projection().unwrap()) >= 2);
}

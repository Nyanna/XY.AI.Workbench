use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_with_encoder::fixture_withEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::incompatible_reason::incompatible_reason;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::layer_encoder::layerEncoder;
use std::option::Option::None;

#[test]
fn projection_tensor_must_be_rank_two() {
    let mut fx = fixture_withEncoder(None, &[("flat.weight", vec![HIDDENEncoderBuild])]);
    fx.desc.projection_layers = vec![layerEncoder("flat.weight")];
    let reason = incompatible_reason(expect_errEncoder(&fx));
    assert!(reason.contains("Rank"), "{reason}");
}

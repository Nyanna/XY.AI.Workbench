use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::proj_name::PROJ_NAME;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::incompatible_reason::incompatible_reason;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::layer_encoder::layerEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;

#[test]
fn several_projection_layers_are_incompatible() {
    let mut fx = with_projection();
    fx.desc.projection_layers.push(layerEncoder(PROJ_NAME));
    let reason = incompatible_reason(expect_errEncoder(&fx));
    assert!(reason.contains('2'), "{reason}");
}

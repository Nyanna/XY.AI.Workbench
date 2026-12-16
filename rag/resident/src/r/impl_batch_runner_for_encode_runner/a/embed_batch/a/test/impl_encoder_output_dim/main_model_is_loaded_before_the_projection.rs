use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::layer_encoder::layerEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use std::convert::Into;

#[test]
fn main_model_is_loaded_before_the_projection() {
    let mut fx = with_projection();
    fx.desc.architecture = "modernbert".into();
    fx.desc.projection_layers = vec![layerEncoder("absent.weight")];
    assert!(matches!(expect_errEncoder(& fx), EncoderBuildError::Incompatible { .. }));
}

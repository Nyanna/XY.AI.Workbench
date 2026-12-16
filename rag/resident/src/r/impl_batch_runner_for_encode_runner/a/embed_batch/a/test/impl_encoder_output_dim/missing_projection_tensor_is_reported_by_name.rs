use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::layer_encoder::layerEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use std::convert::Into;

#[test]
fn missing_projection_tensor_is_reported_by_name() {
    let mut fx = with_projection();
    fx.desc.projection_layers = vec![layerEncoder("absent.weight")];
    assert_eq!(
        expect_errEncoder(& fx), EncoderBuildError::WeightNameMismatch { name : "absent.weight"
        .into() }
    );
}

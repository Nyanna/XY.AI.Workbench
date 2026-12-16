use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use std::convert::Into;

#[test]
fn projection_without_weight_files_is_a_load_error() {
    let mut fx = with_projection();
    fx.desc.weight_paths.clear();
    assert_eq!(
        expect_errEncoder(& fx), EncoderBuildError::Load { reason : "keine Gewichtsdateien"
        .into() }
    );
}

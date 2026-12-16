use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use crate::a::model_config_error::ModelConfigError::Incompatible;

#[test]
fn invalid_descriptor_is_incompatible() {
    let mut fx = plainEncoder();
    fx.desc.dimension = 0;
    let expected = fx.desc.validate().unwrap_err();
    let Incompatible { reason: expected } = expected;
    assert_eq!(expect_errEncoder(& fx), EncoderBuildError::Incompatible { reason : expected });
}

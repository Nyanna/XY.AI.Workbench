use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::incompatible_reason::incompatible_reason;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use crate::a::pooling::Pooling::Cls;

#[test]
fn validation_comes_before_pooling_check() {
    let mut fx = plainEncoder();
    fx.desc.max_seq_len = 0;
    fx.desc.pooling = Cls;
    let reason = incompatible_reason(expect_errEncoder(&fx));
    assert!(! reason.contains("Cls"), "{reason}");
}

use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::hidden_encoder_build::HIDDENEncoderBuild;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::multi_vector_config::MultiVectorConfig;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::incompatible_reason::incompatible_reason;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::multi_vector::multi_vector;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use std::option::Option::Some;

#[test]
fn multi_vector_without_projection_is_incompatible() {
    let mut fx = plainEncoder();
    fx.desc.multi_vector = Some(multi_vector(HIDDENEncoderBuild));
    let reason = incompatible_reason(expect_errEncoder(&fx));
    assert!(reason.contains("Projection-Head fehlt"), "{reason}");
}

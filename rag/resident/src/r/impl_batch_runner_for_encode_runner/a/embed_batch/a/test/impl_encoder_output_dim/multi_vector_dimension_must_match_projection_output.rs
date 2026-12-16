use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::multi_vector_config::MultiVectorConfig;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::proj_out::PROJ_OUT;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::incompatible_reason::incompatible_reason;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::multi_vector::multi_vector;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn multi_vector_dimension_must_match_projection_output() {
    let mut fx = with_projection();
    fx.desc.multi_vector = Some(multi_vector(PROJ_OUT + 1));
    let reason = incompatible_reason(expect_errEncoder(&fx));
    assert!(reason.contains(& PROJ_OUT.to_string()), "{reason}");
    assert!(reason.contains(& (PROJ_OUT + 1).to_string()), "{reason}");
}

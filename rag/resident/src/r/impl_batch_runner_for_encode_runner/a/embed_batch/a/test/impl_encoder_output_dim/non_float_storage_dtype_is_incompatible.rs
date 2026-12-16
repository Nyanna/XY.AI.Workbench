use crate::a::d_type_d::DTypeD;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::incompatible_reason::incompatible_reason;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;

#[test]
fn non_float_storage_dtype_is_incompatible() {
    let mut fx = plainEncoder();
    fx.desc.storage_dtype = DTypeD::U8;
    let reason = incompatible_reason(expect_errEncoder(&fx));
    assert!(reason.contains("storage_dtype"), "{reason}");
}

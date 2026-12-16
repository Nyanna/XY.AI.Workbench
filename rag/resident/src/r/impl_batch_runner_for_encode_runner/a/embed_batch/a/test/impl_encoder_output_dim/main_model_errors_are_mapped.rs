use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::test_dir_encoder_build::TestDirEncoderBuild;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::expect_err_encoder::expect_errEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_with_encoder::fixture_withEncoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::plain_encoder::plainEncoder;
use std::convert::Into;
use std::option::Option::Some;

#[test]
fn main_model_errors_are_mapped() {
    let mut fx = plainEncoder();
    fx.desc.architecture = "modernbert".into();
    assert!(matches!(expect_errEncoder(& fx), EncoderBuildError::Incompatible { .. }));
    let fx = fixture_withEncoder(Some("embeddings.word_embeddings.weight"), &[]);
    assert_eq!(
        expect_errEncoder(& fx), EncoderBuildError::WeightNameMismatch { name :
        "embeddings.word_embeddings.weight".into() }
    );
    let mut fx = plainEncoder();
    fx.desc.config_path = fx._dir.0.join("absent.json");
    assert!(matches!(expect_errEncoder(& fx), EncoderBuildError::Load { .. }));
    let mut fx = plainEncoder();
    fx.desc.weight_paths.clear();
    assert!(matches!(expect_errEncoder(& fx), EncoderBuildError::Load { .. }));
}

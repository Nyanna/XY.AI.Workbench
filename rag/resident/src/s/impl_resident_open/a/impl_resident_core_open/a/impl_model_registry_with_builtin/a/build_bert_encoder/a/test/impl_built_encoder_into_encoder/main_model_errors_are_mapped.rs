use crate::a::encoder_build_error::EncoderBuildError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::test_dir_encoder_build::TestDirEncoderBuild;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::expect_err_encoder::expect_errEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_with_encoder::fixture_withEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::plain_encoder::plainEncoder;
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

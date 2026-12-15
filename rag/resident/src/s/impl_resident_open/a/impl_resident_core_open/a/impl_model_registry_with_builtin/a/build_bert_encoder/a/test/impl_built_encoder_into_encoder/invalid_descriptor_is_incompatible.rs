use crate::a::encoder_build_error::EncoderBuildError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::a::model_config_error::ModelConfigError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::expect_err_encoder::expect_errEncoder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::plain_encoder::plainEncoder;
use crate::a::model_config_error::ModelConfigError::Incompatible;

#[test]
fn invalid_descriptor_is_incompatible() {
    let mut fx = plainEncoder();
    fx.desc.dimension = 0;
    let expected = fx.desc.validate().unwrap_err();
    let Incompatible { reason: expected } = expected;
    assert_eq!(expect_errEncoder(& fx), EncoderBuildError::Incompatible { reason : expected });
}

use crate::a::encoder_build_error::EncoderBuildError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::expect_err_encoder::expect_errEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::layer_encoder::layerEncoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::with_projection::with_projection;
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

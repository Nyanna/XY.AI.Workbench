use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_model::f32_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use std::convert::Into;
use std::string::ToString;

#[test]
fn missing_weight_is_name_mismatch() {
    let err = Projection::from_bytes(&f32_model(true), &layerProjection("other.weight"), 3, 2)
        .unwrap_err();
    assert_eq!(
        err, ProjectionError::WeightNameMismatch { name : "other.weight".into() }
    );
    assert_eq!(err.to_string(), "Gewichtsname passt nicht: other.weight");
}

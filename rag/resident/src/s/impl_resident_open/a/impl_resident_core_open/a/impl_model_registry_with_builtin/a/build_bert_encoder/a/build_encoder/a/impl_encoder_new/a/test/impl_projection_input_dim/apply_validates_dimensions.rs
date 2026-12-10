use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_model::f32_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn apply_validates_dimensions() {
    let p = Projection::from_bytes(&f32_model(true), &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    assert_eq!(p.apply(& []).unwrap(), Vec::< Vec < f32 >>::new());
    let err = p.apply(&[vec![1.0, 2.0, 3.0], vec![1.0, 2.0]]).unwrap_err();
    assert_eq!(err, ProjectionError::InputDimMismatch { expected : 3, actual : 2 });
    assert_eq!(err.to_string(), "Eingabedimension 2 statt 3");
}

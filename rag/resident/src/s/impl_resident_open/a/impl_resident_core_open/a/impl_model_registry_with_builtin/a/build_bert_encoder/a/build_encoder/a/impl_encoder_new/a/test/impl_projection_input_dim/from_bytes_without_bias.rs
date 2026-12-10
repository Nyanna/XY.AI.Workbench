use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_model::f32_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use std::option::Option::None;

#[test]
fn from_bytes_without_bias() {
    let p = Projection::from_bytes(&f32_model(false), &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    assert_eq!(p.bias, None);
    let out = p.apply(&[vec![1.0, 1.0, 1.0]]).unwrap();
    assert_eq!(out, vec![vec![6.0, 15.0]]);
}

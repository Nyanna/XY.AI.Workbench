use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_model::f32_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use std::clone::Clone;
use std::ops::Index;

#[test]
fn apply_is_deterministic_and_keeps_input() {
    let p = Projection::from_bytes(&f32_model(true), &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    let input = vec![vec![0.1, 0.2, 0.3], vec![- 1.5, 2.5, 0.0]];
    let copy = input.clone();
    let a = p.apply(&input).unwrap();
    let b = p.apply(&input).unwrap();
    assert_eq!(input, copy);
    assert_eq!(a, b);
    let expected = (0.0f32 + 1.0 * 0.1 + 2.0 * 0.2 + 3.0 * 0.3) + 10.0;
    assert_eq!(a[0] [0], expected);
}

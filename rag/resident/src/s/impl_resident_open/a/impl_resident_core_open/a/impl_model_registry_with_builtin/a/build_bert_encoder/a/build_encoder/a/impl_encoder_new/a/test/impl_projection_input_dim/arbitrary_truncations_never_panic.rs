use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_model::f32_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use std::clone::Clone;
use std::ops::Index;
use std::ops::IndexMut;

#[test]
fn arbitrary_truncations_never_panic() {
    let full = f32_model(true);
    for n in 0..full.len() {
        let _ = Projection::from_bytes(&full[..n], &layerProjection("proj.weight"), 3, 2);
    }
    let mut corrupted = full.clone();
    for i in 0..corrupted.len() {
        let saved = corrupted[i];
        corrupted[i] = 0xff;
        let _ = Projection::from_bytes(&corrupted, &layerProjection("proj.weight"), 3, 2);
        corrupted[i] = saved;
    }
}

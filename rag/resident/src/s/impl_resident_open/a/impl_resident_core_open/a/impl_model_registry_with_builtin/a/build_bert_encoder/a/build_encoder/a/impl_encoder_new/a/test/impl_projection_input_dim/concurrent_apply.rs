use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::f32_model::f32_model;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::a::impl_encoder_new::a::impl_projection_input_dim::tests::layer_projection::layerProjection;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_apply() {
    let p = Arc::new(
        Projection::from_bytes(&f32_model(true), &layerProjection("proj.weight"), 3, 2).unwrap(),
    );
    let handles: Vec<_> = (0..8)
        .map(|t| {
            let p = Arc::clone(&p);
            std::thread::spawn(move || {
                for i in 0..200 {
                    let x = (t * 1000 + i) as f32;
                    let out = p.apply(&[vec![x, 0.0, 0.0]]).unwrap();
                    assert_eq!(out, vec![vec![x + 10.0, 4.0 * x + 20.0]]);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}

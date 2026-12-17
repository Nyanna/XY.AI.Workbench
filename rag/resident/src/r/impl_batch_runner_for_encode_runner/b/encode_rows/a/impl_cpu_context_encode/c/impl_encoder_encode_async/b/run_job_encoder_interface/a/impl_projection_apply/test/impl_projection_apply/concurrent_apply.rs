use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use std::clone::Clone;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn concurrent_apply() {
    let p = Arc::new(
        Projection::from_bytes(&f32_model(true), &layerProjection("proj.weight"), 3, 2).unwrap(),
    );
    let handles: Vec<_> = (0..8)
        .map(|t| {
            let p = Arc::clone(&p);
            spawn(move || {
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

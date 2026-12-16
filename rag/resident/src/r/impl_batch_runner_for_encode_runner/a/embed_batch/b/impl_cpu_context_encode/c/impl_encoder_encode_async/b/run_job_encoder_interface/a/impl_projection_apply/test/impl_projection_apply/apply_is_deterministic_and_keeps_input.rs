use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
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

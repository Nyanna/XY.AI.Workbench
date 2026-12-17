use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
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

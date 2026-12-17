use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use std::option::Option::None;

#[test]
fn from_bytes_without_bias() {
    let p = Projection::from_bytes(&f32_model(false), &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    assert_eq!(p.bias, None);
    let out = p.apply(&[vec![1.0, 1.0, 1.0]]).unwrap();
    assert_eq!(out, vec![vec![6.0, 15.0]]);
}

use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;

#[test]
fn from_bytes_f32_with_bias() {
    let p = Projection::from_bytes(&f32_model(true), &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    assert_eq!(p.input_dim(), 3);
    assert_eq!(p.output_dim(), 2);
    let out = p.apply(&[vec![1.0, 0.0, - 1.0], vec![1.0, 1.0, 1.0]]).unwrap();
    assert_eq!(out, vec![vec![8.0, 18.0], vec![16.0, 35.0]]);
}

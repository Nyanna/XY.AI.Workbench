use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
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

use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use std::convert::Into;
use std::string::ToString;

#[test]
fn missing_weight_is_name_mismatch() {
    let err = Projection::from_bytes(&f32_model(true), &layerProjection("other.weight"), 3, 2)
        .unwrap_err();
    assert_eq!(
        err, ProjectionError::WeightNameMismatch { name : "other.weight".into() }
    );
    assert_eq!(err.to_string(), "Gewichtsname passt nicht: other.weight");
}

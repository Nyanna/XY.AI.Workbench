use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::raw_file::raw_file;

#[test]
fn metadata_entry_is_not_a_tensor() {
    let header = r#"{"__metadata__":{"format":"pt"}}"#;
    let err = Projection::from_bytes(
        &raw_file(header, &[]),
        &layerProjection("__metadata__"),
        1,
        1,
        )
        .unwrap_err();
    assert!(matches!(err, ProjectionError::WeightNameMismatch { .. }));
}

use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::raw_file::raw_file;

#[test]
fn huge_shape_does_not_panic_or_allocate() {
    let header = r#"{"proj.weight":{"dtype":"F32","shape":[18446744073709551615,18446744073709551615],"data_offsets":[0,0]}}"#;
    let err = Projection::from_bytes(
        &raw_file(header, &[]),
        &layerProjection("proj.weight"),
        usize::MAX,
        usize::MAX,
        )
        .unwrap_err();
    assert!(matches!(err, ProjectionError::Load { .. }));
}

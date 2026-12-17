use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::temp_file_projection::temp_fileProjection;
use std::fs::remove_file;
use std::mem::drop;

#[test]
fn from_file_matches_from_bytes() {
    let bytes = f32_model(true);
    let path = temp_fileProjection(&bytes);
    let from_file = Projection::from_file(&path, &layerProjection("proj.weight"), 3, 2).unwrap();
    let from_bytes = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    assert_eq!(from_file, from_bytes);
    let file = WeightFile::open(&path).unwrap();
    let from_mapped = Projection::from_weight_file(&file, &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    drop(file);
    remove_file(&path).unwrap();
    assert_eq!(from_mapped, from_bytes);
}

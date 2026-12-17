use crate::a::projection::Projection;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::tensor_spec::TensorSpec;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::w_projection::WProjection;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_bytes_projection::f32_bytesProjection;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::safetensors::safetensors;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::spec_projection::specProjection;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::temp_file_projection::temp_fileProjection;
use crate::a::projection_error::ProjectionError::Load;
use std::env::temp_dir;
use std::fs::remove_file;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn from_file_load_errors_carry_the_path() {
    let missing = temp_dir().join("projection_layer_missing_file.safetensors");
    match Projection::from_file(&missing, &layerProjection("proj.weight"), 3, 2).unwrap_err() {
        Load { path, reason } => {
            assert_eq!(path.as_deref(), Some(missing.as_path()));
            assert!(! reason.is_empty());
        }
        other => panic!("unexpected {other:?}"),
    }
    let bytes = safetensors(
        &[
            specProjection("proj.weight", "F32", &[2, 3], f32_bytesProjection(&WProjection)),
            specProjection("other", "F64", &[1], vec![0; 8]),
        ],
    );
    let path = temp_fileProjection(&bytes);
    let err = Projection::from_file(&path, &layerProjection("proj.weight"), 3, 2).unwrap_err();
    assert!(matches!(err, Load { path : Some(_), .. }));
    assert!(err.to_string().starts_with("Load-Error: "));
    remove_file(&path).unwrap();
}

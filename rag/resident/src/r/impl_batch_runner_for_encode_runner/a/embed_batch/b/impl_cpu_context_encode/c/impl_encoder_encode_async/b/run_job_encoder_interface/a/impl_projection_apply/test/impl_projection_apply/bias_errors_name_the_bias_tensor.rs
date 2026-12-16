use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::tensor_spec::TensorSpec;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::w_projection::WProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_bytes_projection::f32_bytesProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::safetensors::safetensors;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::spec_projection::specProjection;
use std::convert::Into;

#[test]
fn bias_errors_name_the_bias_tensor() {
    let bad_shape = safetensors(
        &[
            specProjection("proj.weight", "F32", &[2, 3], f32_bytesProjection(&WProjection)),
            specProjection("proj.bias", "F32", &[3], f32_bytesProjection(&[1.0, 2.0, 3.0])),
        ],
    );
    assert_eq!(
        Projection::from_bytes(& bad_shape, & layerProjection("proj.weight"), 3, 2).unwrap_err(),
        ProjectionError::IncompatibleShape { tensor : "proj.bias".into(), actual :
        vec![3], expected : vec![2], }
    );
    let bad_dtype = safetensors(
        &[
            specProjection("proj.weight", "F32", &[2, 3], f32_bytesProjection(&WProjection)),
            specProjection("proj.bias", "I64", &[2], vec![0; 16]),
        ],
    );
    assert_eq!(
        Projection::from_bytes(& bad_dtype, & layerProjection("proj.weight"), 3, 2).unwrap_err(),
        ProjectionError::IncompatibleDType { tensor : "proj.bias".into(), dtype : "I64"
        .into() }
    );
}

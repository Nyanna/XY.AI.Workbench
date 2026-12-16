use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::tensor_spec::TensorSpec;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::safetensors::safetensors;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::spec_projection::specProjection;
use std::cmp::PartialEq;

#[test]
fn weight_error_wins_over_bias_error() {
    let bytes = safetensors(
        &[
            specProjection("proj.weight", "I64", &[2, 3], vec![0; 48]),
            specProjection("proj.bias", "F32", &[5], vec![0; 20]),
        ],
    );
    let err = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 2).unwrap_err();
    assert!(
        matches!(err, ProjectionError::IncompatibleDType { ref tensor, .. } if tensor ==
        "proj.weight")
    );
}

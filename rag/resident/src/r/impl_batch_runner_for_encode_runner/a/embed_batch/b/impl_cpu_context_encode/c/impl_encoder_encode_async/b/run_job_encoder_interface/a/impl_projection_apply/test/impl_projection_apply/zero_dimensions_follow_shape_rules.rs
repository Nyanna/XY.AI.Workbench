use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::b_::B;
use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::tensor_spec::TensorSpec;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_bytes_projection::f32_bytesProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::safetensors::safetensors;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::spec_projection::specProjection;
use std::vec::Vec;

#[test]
fn zero_dimensions_follow_shape_rules() {
    let bytes = safetensors(
        &[
            specProjection("proj.weight", "F32", &[2, 0], vec![]),
            specProjection("proj.bias", "F32", &[2], f32_bytesProjection(&B)),
        ],
    );
    let p = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 0, 2).unwrap();
    assert_eq!(
        p.apply(& [vec![], vec![]]).unwrap(), vec![vec![10.0, 20.0], vec![10.0, 20.0]]
    );
    let bytes = safetensors(&[specProjection("proj.weight", "F32", &[0, 3], vec![])]);
    let p = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 0).unwrap();
    assert_eq!(p.apply(& [vec![1.0, 2.0, 3.0]]).unwrap(), vec![Vec::< f32 >::new()]);
    let err = Projection::from_bytes(&bytes, &layerProjection("proj.weight"), 3, 1).unwrap_err();
    assert!(matches!(err, ProjectionError::IncompatibleShape { .. }));
}

use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_layer::ProjectionLayer;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::tensor_spec::TensorSpec;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::f32_model::f32_model;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::layer_projection::layerProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::safetensors::safetensors;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::spec_projection::specProjection;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::u16_bytes::u16_bytes;

#[test]
fn from_bytes_f16_and_bf16() {
    let f16w = u16_bytes(&[0x3c00, 0x4000, 0x4200, 0x4400, 0x4500, 0x4600]);
    let bf16w = u16_bytes(&[0x3f80, 0x4000, 0x4040, 0x4080, 0x40a0, 0x40c0]);
    let f16b = u16_bytes(&[0x4900, 0x4d00]);
    let bf16b = u16_bytes(&[0x4120, 0x41a0]);
    let a = safetensors(
        &[
            specProjection("proj.weight", "F16", &[2, 3], f16w),
            specProjection("proj.bias", "F16", &[2], f16b),
        ],
    );
    let b = safetensors(
        &[
            specProjection("proj.weight", "BF16", &[2, 3], bf16w),
            specProjection("proj.bias", "BF16", &[2], bf16b),
        ],
    );
    let reference = Projection::from_bytes(&f32_model(true), &layerProjection("proj.weight"), 3, 2)
        .unwrap();
    assert_eq!(
        Projection::from_bytes(& a, & layerProjection("proj.weight"), 3, 2).unwrap(), reference
    );
    assert_eq!(
        Projection::from_bytes(& b, & layerProjection("proj.weight"), 3, 2).unwrap(), reference
    );
}

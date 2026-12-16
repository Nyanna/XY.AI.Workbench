use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::tensor_spec::TensorSpec;
use std::vec::Vec;

pub(crate) fn specProjection(
    name: &'static str,
    dtype: &'static str,
    shape: &[usize],
    data: Vec<u8>,
) -> TensorSpec {
    TensorSpec {
        name,
        dtype,
        shape: shape.to_vec(),
        data,
    }
}

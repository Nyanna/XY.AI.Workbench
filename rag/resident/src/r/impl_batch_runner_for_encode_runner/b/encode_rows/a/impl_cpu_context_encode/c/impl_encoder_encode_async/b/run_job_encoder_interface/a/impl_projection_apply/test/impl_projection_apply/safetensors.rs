use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::tensor_spec::TensorSpec;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_projection_apply::impl_projection_apply::tests::raw_file::raw_file;
use std::vec::Vec;

pub(crate) fn safetensors(specs: &[TensorSpec]) -> Vec<u8> {
    let mut entries = Vec::new();
    let mut data = Vec::new();
    for s in specs {
        let begin = data.len();
        data.extend_from_slice(&s.data);
        entries
            .push(
                format!(
                    "\"{}\":{{\"dtype\":\"{}\",\"shape\":{:?},\"data_offsets\":[{},{}]}}",
                    s.name, s.dtype, s.shape, begin, data.len()
                ),
            );
    }
    let header = format!("{{{}}}", entries.join(","));
    raw_file(&header, &data)
}

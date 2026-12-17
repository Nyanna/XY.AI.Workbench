use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::impl_transformer_model_encode::tests::vocab_transformer::VOCABTransformer;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn inputsTransformer(rows: usize, seq: usize) -> (Vec<u32>, Vec<u32>) {
    let ids = (0..rows * seq)
        .map(|i| ((i * 7 + (i / seq) * 3 + 1) % VOCABTransformer) as u32)
        .collect();
    (ids, vec![1; rows * seq])
}

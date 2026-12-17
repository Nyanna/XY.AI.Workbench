use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::pool_norm_output::PoolNormOutput;
use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::b::impl_pool_norm_apply::impl_pool_norm_apply::tests::pn_pooling::pnPooling;
use crate::a::pooling::Pooling::PerToken;
use std::ops::Index;

#[test]
fn none_pooling_copies_and_counts_padding() {
    let p = pnPooling(PerToken, Normalization::L2, 2);
    let hidden = [3.0, 4.0, 0.0, 0.0];
    let out = p.apply(&hidden, &[1, 0], 1, 2).unwrap();
    assert_eq!(out.num_vectors, 2);
    assert_eq!(out.degenerate_count, 1);
    assert!((out.vectors[0] - 0.6).abs() < 1e-6);
    assert!((out.vectors[1] - 0.8).abs() < 1e-6);
}

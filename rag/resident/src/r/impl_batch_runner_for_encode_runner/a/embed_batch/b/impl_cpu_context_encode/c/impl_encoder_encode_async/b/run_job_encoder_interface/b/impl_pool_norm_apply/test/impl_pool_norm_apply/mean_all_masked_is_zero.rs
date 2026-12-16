use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::pool_norm_output::PoolNormOutput;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::b::impl_pool_norm_apply::impl_pool_norm_apply::tests::pn_pooling::pnPooling;
use crate::a::pooling::Pooling::Mean;
use std::iter::Iterator;

#[test]
fn mean_all_masked_is_zero() {
    let p = pnPooling(Mean, Normalization::L2, 2);
    let out = p.apply(&[f32::NAN; 4], &[0, 0], 1, 2).unwrap();
    assert_eq!(out.vectors.len(), 2);
    assert_eq!(out.num_vectors, 1);
    assert_eq!(out.degenerate_count, 1);
    assert!(out.vectors.iter().all(| v | * v == 0.0));
}

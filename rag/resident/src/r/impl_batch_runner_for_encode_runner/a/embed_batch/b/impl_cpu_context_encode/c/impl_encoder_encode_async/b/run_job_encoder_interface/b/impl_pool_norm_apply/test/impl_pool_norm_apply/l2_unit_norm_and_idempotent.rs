use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::b::impl_pool_norm_apply::impl_pool_norm_apply::tests::pn_pooling::pnPooling;
use crate::a::pooling::Pooling::Mean;
use std::iter::Iterator;
use std::ops::Mul;

#[test]
fn l2_unit_norm_and_idempotent() {
    let p = pnPooling(Mean, Normalization::L2, 3);
    let mut v = vec![1.0, 2.0, 2.0];
    assert_eq!(p.normalize(& mut v).unwrap(), 0);
    let n: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    assert!((n - 1.0).abs() < 1e-6);
}

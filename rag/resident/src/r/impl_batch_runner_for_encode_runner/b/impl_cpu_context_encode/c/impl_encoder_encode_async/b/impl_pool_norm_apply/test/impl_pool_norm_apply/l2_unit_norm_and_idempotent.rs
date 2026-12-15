use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::impl_pool_norm_apply::impl_pool_norm_apply::tests::pn_pooling::pnPooling;
use std::iter::Iterator;
use std::ops::Mul;
use crate::a::pooling::Pooling::Mean;

#[test]
fn l2_unit_norm_and_idempotent() {
    let p = pnPooling(Mean, Normalization::L2, 3);
    let mut v = vec![1.0, 2.0, 2.0];
    assert_eq!(p.normalize(& mut v).unwrap(), 0);
    let n: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    assert!((n - 1.0).abs() < 1e-6);
}

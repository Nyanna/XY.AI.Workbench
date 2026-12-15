use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::impl_pool_norm_apply::impl_pool_norm_apply::tests::pn_pooling::pnPooling;
use crate::a::normalization::Normalization::None;
use crate::a::pooling::Pooling::Mean;

#[test]
fn normalization_none_unchanged() {
    let p = pnPooling(Mean, None, 2);
    let mut v = vec![0.0, 0.0, 5.0, 5.0];
    assert_eq!(p.normalize(& mut v).unwrap(), 0);
    assert_eq!(v, vec![0.0, 0.0, 5.0, 5.0]);
}

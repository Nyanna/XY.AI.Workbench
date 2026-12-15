use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::impl_pool_norm_apply::impl_pool_norm_apply::tests::pn_pooling::pnPooling;
use crate::a::normalization::Normalization::None;
use crate::a::pooling::Pooling::Mean;

#[test]
fn mean_ignores_padding_even_nan() {
    let p = pnPooling(Mean, None, 2);
    let hidden = [1.0, 2.0, 3.0, 4.0, f32::NAN, f32::INFINITY];
    let out = p.pool(&hidden, &[1, 1, 0], 1, 3).unwrap();
    assert_eq!(out, vec![2.0, 3.0]);
}

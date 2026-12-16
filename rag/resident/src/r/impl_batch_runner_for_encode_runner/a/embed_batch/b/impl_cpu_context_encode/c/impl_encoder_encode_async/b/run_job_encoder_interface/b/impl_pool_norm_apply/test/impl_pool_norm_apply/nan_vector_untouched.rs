use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::b::impl_pool_norm_apply::impl_pool_norm_apply::tests::pn_pooling::pnPooling;
use crate::a::pooling::Pooling::Mean;
use std::ops::Index;

#[test]
fn nan_vector_untouched() {
    let p = pnPooling(Mean, Normalization::L2, 2);
    let mut v = vec![f32::NAN, 1.0];
    assert_eq!(p.normalize(& mut v).unwrap(), 0);
    assert!(v[0].is_nan());
    assert_eq!(v[1], 1.0);
}

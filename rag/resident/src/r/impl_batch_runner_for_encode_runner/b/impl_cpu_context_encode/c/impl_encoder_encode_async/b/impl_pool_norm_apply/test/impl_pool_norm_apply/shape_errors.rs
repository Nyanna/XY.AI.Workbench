use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::b::impl_pool_norm_apply::impl_pool_norm_apply::tests::pn_pooling::pnPooling;
use std::result::Result::Err;
use crate::a::normalization::Normalization::None;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;

#[test]
fn shape_errors() {
    let p = pnPooling(Mean, Normalization::L2, 2);
    assert!(
        matches!(p.pool(& [1.0; 3], & [1], 1, 1), Err(PoolNormError::ShapeMismatch(_)))
    );
    assert!(
        matches!(p.pool(& [1.0; 2], & [1, 1], 1, 1),
        Err(PoolNormError::ShapeMismatch(_)))
    );
    assert!(matches!(p.normalize(& mut [1.0; 3]), Err(PoolNormError::ShapeMismatch(_))));
    assert_eq!(p.normalize(& mut []).unwrap(), 0);
    let n = pnPooling(PerToken, None, 2);
    assert!(
        matches!(n.pool(& [1.0; 2], & [1, 1], 1, 1),
        Err(PoolNormError::ShapeMismatch(_)))
    );
}

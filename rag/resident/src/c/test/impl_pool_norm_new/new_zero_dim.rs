use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use std::result::Result::Err;

#[test]
fn new_zero_dim() {
    assert_eq!(
        PoolNorm::new(Pooling::Mean, Normalization::L2, 0),
        Err(PoolNormError::ZeroDimension)
    );
}

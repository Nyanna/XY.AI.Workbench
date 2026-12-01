use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::b::build_batches::build_batches;
#[cfg(test)]
use crate::b::impl_batch_to_bytes::tests::cfg_batching::cfgBatching;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn invalid_config_and_empty() {
    assert_eq!(build_batches(& [], & cfgBatching(0, 8)), Err(BatchErrorBatching::InvalidConfig));
    assert_eq!(build_batches(& [], & cfgBatching(8, 0)), Err(BatchErrorBatching::InvalidConfig));
    assert_eq!(build_batches(& [], & cfgBatching(8, 8)), Ok(vec![]));
}

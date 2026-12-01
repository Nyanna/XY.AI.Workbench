use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::b::build_batches::build_batches;
#[cfg(test)]
use crate::b::impl_batch_to_bytes::tests::cfg_batching::cfgBatching;
use std::ops::Index;

#[test]
fn serialization() {
    let seqs = vec![vec![1, 2]];
    let b = build_batches(&seqs, &cfgBatching(100, 2)).unwrap();
    let bytes = b[0].to_bytes();
    assert_eq!(bytes.len(), 2 * 2 * 4);
    assert_eq!(& bytes[..4], & 1u32.to_le_bytes());
    assert_eq!(& bytes[8..12], & 1u32.to_le_bytes());
    assert_eq!(b[0].positions_to_bytes(), 0u32.to_le_bytes().to_vec());
}

use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::b::build_batches::build_batches;
#[cfg(test)]
use crate::b::impl_batch_to_bytes::tests::cfg_batching::cfgBatching;
use std::ops::Index;

#[test]
fn splits_by_budget_and_oversize_single() {
    let seqs = vec![vec![1; 10], vec![1; 10], vec![1; 100]];
    let b = build_batches(&seqs, &cfgBatching(64, 200)).unwrap();
    assert_eq!(b.len(), 2);
    assert_eq!(b[0].rows(), 2);
    assert_eq!(b[1].rows(), 1);
    assert_eq!(b[1].seq_len(), 128);
}

use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::b::build_batches::build_batches;
#[cfg(test)]
use crate::b::impl_batch_to_bytes::tests::cfg_batching::cfgBatching;
use std::ops::Index;

#[test]
fn truncates() {
    let seqs = vec![vec![1, 2, 3, 4, 5]];
    let b = build_batches(&seqs, &cfgBatching(100, 3)).unwrap();
    assert_eq!(b[0].seq_len(), 3);
    assert_eq!(b[0].input_ids(), & [1, 2, 3]);
    assert_eq!(b[0].attention_mask(), & [1, 1, 1]);
}

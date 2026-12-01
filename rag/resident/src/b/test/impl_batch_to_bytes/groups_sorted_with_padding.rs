use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::b::build_batches::build_batches;
#[cfg(test)]
use crate::b::impl_batch_to_bytes::tests::cfg_batching::cfgBatching;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn groups_sorted_with_padding() {
    let seqs = vec![vec![1, 2, 3], vec![], vec![4]];
    let b = build_batches(&seqs, &cfgBatching(1000, 100)).unwrap();
    assert_eq!(b.len(), 1);
    let b = &b[0];
    assert_eq!(b.rows(), 3);
    assert_eq!(b.seq_len(), 32);
    assert_eq!(b.positions(), & [1, 2, 0]);
    assert_eq!(& b.input_ids() [..32], & [7u32; 32] [..]);
    assert_eq!(b.attention_mask() [..32].iter().sum::< u32 > (), 0);
    assert_eq!(b.attention_mask() [64..].iter().sum::< u32 > (), 3);
    assert_eq!(b.input_ids() [64..67], [1, 2, 3]);
}

use crate::a::padded_len::a::buckets::BUCKETS;
use std::cmp::Ord;
use std::iter::Iterator;

pub(crate) fn padded_len(len: usize, max_seq_len: usize) -> usize {
    let t = len.min(max_seq_len);
    let p = BUCKETS.iter().copied().find(|&b| b >= t).unwrap_or(t);
    p.min(max_seq_len).max(1)
}

#[cfg(test)]
#[path = "test/padded_len.rs"]
mod tests;

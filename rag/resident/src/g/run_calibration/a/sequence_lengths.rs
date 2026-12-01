use std::cmp::Ord;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn sequence_lengths(max_seq_len: usize, start: usize, factor: usize) -> Vec<usize> {
    if max_seq_len < start {
        return vec![max_seq_len];
    }
    let factor = factor.max(2);
    let mut out = Vec::new();
    let mut v = start.max(1);
    while v <= max_seq_len {
        out.push(v);
        match v.checked_mul(factor) {
            Some(n) => v = n,
            None => break,
        }
    }
    if out.last() != Some(&max_seq_len) {
        out.push(max_seq_len);
    }
    out
}

#[cfg(test)]
#[path = "test/sequence_lengths.rs"]
mod tests;

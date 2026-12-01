use std::cmp::Ord;
use std::convert::From;
use std::ops::Range;
use std::vec::Vec;

/// Contiguous, non-empty ranges that cover `0..docs` exactly.
pub(crate) fn split_ranges(docs: usize, parts: usize) -> Vec<Range<usize>> {
    let parts = parts.clamp(1, docs.max(1));
    let base = docs / parts;
    let extra = docs % parts;
    let mut ranges = Vec::with_capacity(parts);
    let mut start = 0;
    for i in 0..parts {
        let len = base + usize::from(i < extra);
        if len > 0 {
            ranges.push(start..start + len);
        }
        start += len;
    }
    ranges
}

#[cfg(test)]
#[path = "test/split_ranges.rs"]
mod tests;

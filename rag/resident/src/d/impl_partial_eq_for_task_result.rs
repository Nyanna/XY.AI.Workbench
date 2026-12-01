use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl PartialEq for TaskResult {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (TaskResult::Embeddings(a), TaskResult::Embeddings(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| slice_bits_eq(x, y))
            }
            (TaskResult::EntryRefs(a), TaskResult::EntryRefs(b)) => a == b,
            (TaskResult::Hits(a), TaskResult::Hits(b)) => a == b,
            (TaskResult::Scores(a), TaskResult::Scores(b)) => slice_bits_eq(a, b),
            _ => false,
        }
    }
}

fn slice_bits_eq(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

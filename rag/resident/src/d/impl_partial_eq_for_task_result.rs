use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::c::task_result::TaskResult;
use crate::c::task_result::TaskResult::Embeddings;
use crate::c::task_result::TaskResult::EntryRefs;
use crate::c::task_result::TaskResult::Hits;
use crate::c::task_result::TaskResult::Scores;
use std::cmp::PartialEq;
use std::iter::Iterator;

impl PartialEq for TaskResult {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Embeddings(a), Embeddings(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| slice_bits_eq(x, y))
            }
            (EntryRefs(a), EntryRefs(b)) => a == b,
            (Hits(a), Hits(b)) => a == b,
            (Scores(a), Scores(b)) => slice_bits_eq(a, b),
            _ => false,
        }
    }
}

fn slice_bits_eq(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

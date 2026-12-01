use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use std::clone::Clone;
use std::vec::Vec;

#[non_exhaustive]
#[derive(Debug, Clone)]
pub(crate) enum TaskResult {
    Embeddings(Vec<Vec<f32>>),
    EntryRefs(Vec<EntryId>),
    Hits(Vec<HitResult>),
    Scores(Vec<f32>),
}

#[cfg(test)]
#[path = "test/task_result.rs"]
mod tests;

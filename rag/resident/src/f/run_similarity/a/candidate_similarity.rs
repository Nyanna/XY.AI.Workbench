use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::vec::Vec;

#[derive(Debug, Clone)]
pub(crate) struct CandidateSimilarity {
    pub(crate) id: EntryId,
    pub(crate) vector: Vec<f32>,
    pub(crate) stale: bool,
}

#[cfg(test)]
#[path = "test/candidate_similarity.rs"]
mod tests;

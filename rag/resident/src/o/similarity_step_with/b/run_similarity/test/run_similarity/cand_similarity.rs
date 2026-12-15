use crate::b::candidate_similarity::CandidateSimilarity;
use crate::a::entry_id::EntryId;

pub(crate) fn candSimilarity(id: u64, v: &[f32], stale: bool) -> CandidateSimilarity {
    CandidateSimilarity {
        id: EntryId(id),
        vector: v.to_vec(),
        stale,
    }
}

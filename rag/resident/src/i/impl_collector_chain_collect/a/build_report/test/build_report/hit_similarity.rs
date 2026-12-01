use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
#[cfg(test)]
use crate::i::impl_collector_chain_collect::a::build_report::build_report::tests::eid_similarity::eidSimilarity;

pub(crate) fn hitSimilarity(id: u64, score: f32, stale: bool) -> HitResult {
    HitResult { id: eidSimilarity(id), score, stale }
}

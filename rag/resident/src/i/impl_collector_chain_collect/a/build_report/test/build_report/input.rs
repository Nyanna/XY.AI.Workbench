use crate::b::hit_result::HitResult;
use crate::c::scored_hit_result::ScoredHitResult;
use std::vec::Vec;

pub(crate) fn input(hits: Vec<HitResult>) -> ScoredHitResult {
    ScoredHitResult {
        scored_count: hits.len(),
        dropped_count: 0,
        hits,
    }
}

use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use std::cmp::Ord;
use std::cmp::Ordering::Equal;
use std::cmp::Ordering::Greater;
use std::cmp::Ordering::Less;
use std::cmp::Ordering;
use std::cmp::PartialOrd;

pub(crate) fn rank_orderSimilarity(a: &HitResult, b: &HitResult) -> Ordering {
    match (a.score.is_nan(), b.score.is_nan()) {
        (true, true) => a.id.cmp(&b.id),
        (true, false) => Greater,
        (false, true) => Less,
        (false, false) => {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(Equal)
                .then_with(|| a.id.cmp(&b.id))
        }
    }
}

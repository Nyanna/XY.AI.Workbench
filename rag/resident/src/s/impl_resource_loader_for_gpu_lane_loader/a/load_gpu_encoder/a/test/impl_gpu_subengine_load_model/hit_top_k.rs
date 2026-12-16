use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;

pub(crate) fn hitTopK(id: u64, score: f32, stale: bool) -> HitResult {
    HitResult { id: EntryId(id), score, stale }
}

use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use std::cmp::PartialEq;

impl PartialEq for HitResult {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.score.to_bits() == other.score.to_bits()
            && self.stale == other.stale
    }
}

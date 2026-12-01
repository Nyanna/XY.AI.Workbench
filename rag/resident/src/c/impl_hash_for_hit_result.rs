use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use std::hash::Hash;
use std::hash::Hasher;

impl Hash for HitResult {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.score.to_bits().hash(state);
        self.stale.hash(state);
    }
}

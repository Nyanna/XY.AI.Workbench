use crate::q::resident::Resident;
use std::sync::atomic::Ordering;

impl Resident {
    /// Total hits omitted because their index entries disappeared after scoring.
    pub fn discarded_search_hits(&self) -> u64 {
        self.discarded_search_hits.load(Ordering::Relaxed)
    }
}

use std::sync::atomic::Ordering::Relaxed;
use crate::q::resident::Resident;

impl Resident {
    /// Total hits omitted because their index entries disappeared after scoring.
    pub fn discarded_search_hits(&self) -> u64 {
        self.discarded_search_hits.load(Relaxed)
    }
}

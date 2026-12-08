use crate::a::precision::Precision;
use crate::t::resident_error::ResidentError;
use crate::t::search_hit::SearchHit;
use crate::u::resident::Resident;
use crate::v::resolve_search_hits::resolve_search_hits;
use std::sync::atomic::Ordering;

impl Resident {
    /// Searches an open index and returns up to `top_k` hits, highest score first.
    /// Each sub-engine uses the calibrated scoring profile closest to `precision`.
    pub fn search(
        &self,
        index: &str,
        query: &str,
        top_k: usize,
        precision: Precision,
    ) -> Result<Vec<SearchHit>, ResidentError> {
        let hits = self.core.search_vector(query, index, top_k, precision)?;
        if hits.is_empty() {
            return Ok(Vec::new());
        }
        let index = self.core.store(index)?.index();
        resolve_search_hits(index.as_ref(), hits, &self.discarded_search_hits)
    }

    /// Total hits omitted because their index entries disappeared after scoring.
    pub fn discarded_search_hits(&self) -> u64 {
        self.discarded_search_hits.load(Ordering::Relaxed)
    }
}

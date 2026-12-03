use crate::a::precision::Precision;
use crate::t::resident_error::ResidentError;
use crate::t::search_hit::SearchHit;
use crate::u::resident::Resident;
impl Resident {
    /// `precision` is the scoring wish; each sub-engine uses its closest calibrated profile.
    pub fn search(
        &self,
        index: &str,
        query: &str,
        top_k: usize,
        precision: Precision,
    ) -> Result<Vec<SearchHit>, ResidentError> {
        Err(ResidentError::Config("not wired".to_string()))
    }
}

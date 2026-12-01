use crate::t::resident_error::ResidentError;
use crate::t::search_hit::SearchHit;
use crate::u::resident::Resident;

impl Resident {
    pub fn search(
        &self,
        index: &str,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<SearchHit>, ResidentError> {
        Err(ResidentError::Config("not wired".to_string()))
    }
}

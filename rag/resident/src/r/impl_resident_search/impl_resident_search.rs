use crate::b::hit_result::HitResult;
use crate::g::index_store::IndexStore;
use crate::a::precision::Precision;
use crate::q::resident::Resident;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::r::impl_resident_search::a::search_hit::SearchHit;
use crate::b::task_options::TaskOptions;
use crate::r::impl_resident_search::b::resolve_search_hits::resolve_search_hits::resolve_search_hits;
use std::convert::AsRef;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Resident {
    /// Searches an open index and returns up to `top_k` hits, highest score first.
    /// The task-wide `precision` wish applies to query encoding and similarity scoring.
    pub fn search(
        &self,
        index: &str,
        query: &str,
        top_k: usize,
        options: TaskOptions,
    ) -> Result<Vec<SearchHit>, ResidentError> {
        let hits = self.core.search_vector(query, index, top_k, options.precision)?;
        if hits.is_empty() {
            return Ok(Vec::new());
        }
        let index = self.core.store(index)?.index();
        resolve_search_hits(index.as_ref(), hits, &self.discarded_search_hits)
    }
}

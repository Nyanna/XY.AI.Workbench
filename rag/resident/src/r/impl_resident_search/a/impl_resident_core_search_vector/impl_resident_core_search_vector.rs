use crate::b::hit_result::HitResult;
use crate::g::index_store::IndexStore;
use crate::a::precision::Precision;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Config;
use crate::a::resident_error::ResidentError::Index;
use std::borrow::ToOwned;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl ResidentCore {
    pub(crate) fn search_vector(
        &self,
        query_text: &str,
        index: &str,
        top_k: usize,
        precision: Precision,
    ) -> Result<Vec<HitResult>, ResidentError> {
        if query_text.trim().is_empty() {
            return Err(Config("search query is empty".to_owned()));
        }
        self.store(index)
            .map_err(|error| match error {
                Index(message) => Config(message),
                other => other,
            })?;
        if top_k == 0 {
            return Ok(Vec::new());
        }
        let vector = self.embed_query(query_text, precision)?;
        let mut hits = self.similarity(vector, index, top_k, precision)?;
        hits.sort_by(|left, right| right.score.total_cmp(&left.score));
        hits.truncate(top_k);
        Ok(hits)
    }
}

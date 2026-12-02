use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use crate::d::index::Index;
use crate::d::scope::Scope;
use crate::f::run_similarity::a::candidate_similarity::CandidateSimilarity;
use crate::f::run_similarity::b::candidate_source::CandidateSource;
use crate::t::decode_vector::decode_vector;
use crate::t::index_store::IndexStore;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

/// Every stored vector of the store, decoded to f32; only `Scope::All` is supported.
impl CandidateSource for IndexStore {
    fn candidates(
        &self,
        index: &IndexId,
        scope: &Scope,
        _precision: Precision,
        _extensions: &Extensions,
    ) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity> {
        if *index != self.id {
            return Err(SourceErrorSimilarity(format!("index {index} is not index {}", self.id)));
        }
        if *scope != Scope::All {
            return Err(SourceErrorSimilarity(format!("scope {scope:?} is not supported")));
        }
        let store = self.index();
        let dtype = store.dtype();
        let mut candidates = Vec::new();
        for (id, _) in store.stamps() {
            let payload = store.read(id);
            if payload.vector.is_empty() {
                continue;
            }
            let vector = decode_vector(dtype, &payload.vector)
                .map_err(|e| SourceErrorSimilarity(e.to_string()))?;
            candidates.push(CandidateSimilarity { id, vector, stale: false });
        }
        Ok(candidates)
    }
}

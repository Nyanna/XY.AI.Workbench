use crate::d::scope::Scope::All;
use crate::b::candidate_similarity::CandidateSimilarity;
use crate::e::candidate_source::CandidateSource;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::a::extensions::Extensions;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::payload_index::PayloadIndex;
use crate::a::precision::Precision;
use crate::a::resident_error::ResidentError;
use crate::d::scope::Scope;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use crate::a::stamp::Stamp;
use crate::b::decode_vector::decode_vector;
use std::cmp::PartialEq;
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
        if *scope != All {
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

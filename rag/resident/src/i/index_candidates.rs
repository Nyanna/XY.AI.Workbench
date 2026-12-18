use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::a::source_error_similarity::SourceErrorSimilarity;
use crate::b::candidate_similarity::CandidateSimilarity;
use crate::b::decode_vector::decode_vector;
use crate::d::index::Index;
use crate::d::scope::Scope;
use crate::d::scope::Scope::All;
use crate::e::candidate_source::CandidateSource;

pub(crate) fn index_candidates(
    own: &IndexId, store: &dyn Index, index: &IndexId, scope: &Scope,
) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity> {
    if index != own {
        return Err(SourceErrorSimilarity(format!("index {index} is not index {own}")));
    }
    if *scope != All {
        return Err(SourceErrorSimilarity(format!("scope {scope:?} is not supported")));
    }
    let dtype = store.dtype();
    let mut candidates = Vec::new();
    for (id, _) in store.stamps() {
        let payload = store.read(id);
        if payload.vector.is_empty() { continue; }
        let vector = decode_vector(dtype, &payload.vector)
            .map_err(|e| SourceErrorSimilarity(e.to_string()))?;
        candidates.push(CandidateSimilarity { id, vector, stale: false });
    }
    Ok(candidates)
}

impl CandidateSource for &dyn Index {
    fn candidates(
        &self, index: &IndexId, scope: &Scope, _precision: Precision, _extensions: &Extensions,
    ) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity> {
        index_candidates(&self.id(), *self, index, scope)
    }
}

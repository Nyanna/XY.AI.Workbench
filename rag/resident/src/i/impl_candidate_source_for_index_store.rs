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
use crate::d::scope::Scope::All;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use crate::i::index_candidates::index_candidates;
/// Every stored vector of the store, decoded to f32; only `Scope::All` is supported.
impl CandidateSource for IndexStore {
    fn candidates(
        &self,
        index: &IndexId,
        scope: &Scope,
        _precision: Precision,
        _extensions: &Extensions,
    ) -> Result<Vec<CandidateSimilarity>, SourceErrorSimilarity> {
        index_candidates(&self.id, self.index().as_ref(), index, scope)
    }
}

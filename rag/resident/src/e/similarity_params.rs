use crate::a::extensions::Extensions;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::d::scope::Scope;
use crate::a::scoring::Scoring;
use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SimilarityParams {
    pub(crate) index: IndexId,
    pub(crate) top_k: usize,
    pub(crate) scope: Scope,
    pub(crate) scoring: Scoring,
    pub(crate) precision: Precision,
    pub(crate) extensions: Extensions,
}

#[cfg(test)]
#[path = "test/similarity_params.rs"]
mod tests;

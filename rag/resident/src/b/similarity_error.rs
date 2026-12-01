use crate::a::source_error_similarity::SourceErrorSimilarity;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SimilarityError {
    EmptyQueryVector { query: usize },
    Source(SourceErrorSimilarity),
}

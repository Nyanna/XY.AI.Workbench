use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::a::target_error::TargetError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EmbeddingError {
    Backend(BackendErrorEmbedding),
    Target(TargetError),
    CountMismatch { expected: usize, got: usize },
}

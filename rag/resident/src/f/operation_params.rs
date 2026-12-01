use crate::a::embedding_mode::EmbeddingMode;
use crate::e::resource_requirements::ResourceRequirements;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::option::Option;

/// Immutable after construction; usable as a key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct OperationParams {
    pub(crate) requirements: ResourceRequirements,
    pub(crate) mode: Option<EmbeddingMode>,
    pub(crate) top_k: Option<usize>,
    pub(crate) dimension: Option<usize>,
}

use crate::a::embedding_mode::EmbeddingMode;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EntryMetadata {
    pub(crate) text: String,
    pub(crate) model: ModelId,
    pub(crate) mode: EmbeddingMode,
    pub(crate) precision: Precision,
}

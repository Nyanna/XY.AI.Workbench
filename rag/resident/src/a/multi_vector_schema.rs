use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

/// Multi-vector parameters per model variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MultiVectorSchema {
    pub(crate) query_marker: String,
    pub(crate) document_marker: String,
    pub(crate) max_query_len: usize,
    pub(crate) max_document_len: usize,
    pub(crate) mask_token_id: u32,
}

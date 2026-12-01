use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MultiVectorConfig {
    pub(crate) max_query_len: usize,
    pub(crate) max_document_len: usize,
    pub(crate) query_marker: String,
    pub(crate) document_marker: String,
    pub(crate) dimension: usize,
    pub(crate) skiplist: Vec<String>,
}

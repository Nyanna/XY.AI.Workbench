use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TokenizerSchema {
    pub(crate) query_prefix: String,
    pub(crate) passage_prefix: String,
}

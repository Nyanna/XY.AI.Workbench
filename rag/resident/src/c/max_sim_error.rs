use crate::b::source_error_query::SourceErrorQuery;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MaxSimError {
    Unavailable(String),
    Source(SourceErrorQuery),
    InvalidDim,
    Shape { what: &'static str, index: usize, len: u64, dim: usize },
    Mismatch(String),
    Launch(String),
}

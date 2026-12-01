use crate::b::source_error_query::SourceErrorQuery;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TopKError {
    Source(SourceErrorQuery),
    ScoreLen { expected: usize, got: usize },
    Mismatch { what: &'static str },
}

#[cfg(test)]
#[path = "test/top_k_error.rs"]
mod tests;

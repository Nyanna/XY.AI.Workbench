use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BatchErrorBatching {
    /// token_budget == 0 or max_seq_len == 0
    InvalidConfig,
}

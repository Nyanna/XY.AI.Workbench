use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BatchConfig {
    pub(crate) token_budget: usize,
    pub(crate) max_seq_len: usize,
    pub(crate) pad_token_id: u32,
}

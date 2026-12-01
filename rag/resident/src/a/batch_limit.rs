use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BatchLimit {
    /// Encoder: rows * padded sequence length <= budget.
    Tokens { token_budget: usize, max_seq_len: usize, pad_token_id: u32 },
    /// Non-encoder: at most `n` tasks per batch.
    Tasks(usize),
}

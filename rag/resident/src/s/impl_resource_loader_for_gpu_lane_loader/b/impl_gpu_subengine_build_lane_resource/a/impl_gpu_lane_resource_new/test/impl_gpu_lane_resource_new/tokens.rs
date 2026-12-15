use crate::a::batch_limit::BatchLimit;
use crate::a::batch_limit::BatchLimit::Tokens;

pub(crate) fn tokens(token_budget: usize, max_seq_len: usize) -> BatchLimit {
    Tokens {
        token_budget,
        max_seq_len,
        pad_token_id: 0,
    }
}

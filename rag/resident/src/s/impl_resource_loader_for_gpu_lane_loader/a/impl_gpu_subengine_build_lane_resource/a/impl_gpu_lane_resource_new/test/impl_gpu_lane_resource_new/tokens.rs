use crate::a::batch_limit::BatchLimit;

pub(crate) fn tokens(token_budget: usize, max_seq_len: usize) -> BatchLimit {
    BatchLimit::Tokens {
        token_budget,
        max_seq_len,
        pad_token_id: 0,
    }
}

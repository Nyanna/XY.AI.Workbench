use crate::a::batch_limit::BatchLimit;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::batch_limit::BatchLimit::Tokens;

impl BatchLimit {
    pub(crate) fn is_valid(&self) -> bool {
        match self {
            Tokens { token_budget, max_seq_len, .. } => {
                *token_budget > 0 && *max_seq_len > 0
            }
            Tasks(n) => *n > 0,
        }
    }
}

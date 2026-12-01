use crate::a::batch_config::BatchConfig;

pub(crate) fn cfgBatching(budget: usize, max: usize) -> BatchConfig {
    BatchConfig {
        token_budget: budget,
        max_seq_len: max,
        pad_token_id: 7,
    }
}

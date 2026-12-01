use crate::a::batch_config::BatchConfig;
#[cfg(test)]
use crate::k::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::pad_text::PADText;

pub(crate) fn configText() -> BatchConfig {
    BatchConfig {
        token_budget: 64,
        max_seq_len: 32,
        pad_token_id: PADText,
    }
}

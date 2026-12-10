use crate::a::chunking_config::ChunkingConfig;
use std::default::Default;

#[test]
fn default_fits_encoder_window() {
    let config = ChunkingConfig::default();
    assert!(config.max_tokens > 0);
    assert!(config.overlap_tokens < config.max_tokens);
    assert!(config.max_tokens <= 512 - 16, "needs room for special tokens and prefix");
}

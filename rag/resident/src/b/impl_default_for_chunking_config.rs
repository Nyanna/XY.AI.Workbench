use crate::a::chunking_config::ChunkingConfig;
use std::default::Default;

impl Default for ChunkingConfig {
    fn default() -> Self {
        Self {
            max_tokens: 256,
            overlap_tokens: 32,
        }
    }
}

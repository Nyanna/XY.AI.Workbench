use crate::t::chunking_config::ChunkingConfig;
use std::default::Default;

impl Default for ChunkingConfig {
    // Fits a 512-token encoder window with room for special tokens and the passage prefix.
    fn default() -> Self {
        Self { max_tokens: 448, overlap_tokens: 64 }
    }
}

#[cfg(test)]
#[path = "test/impl_default_for_chunking_config.rs"]
mod tests;

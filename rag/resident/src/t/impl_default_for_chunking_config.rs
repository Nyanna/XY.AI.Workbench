use crate::t::chunking_config::ChunkingConfig;
use std::default::Default;
impl Default for ChunkingConfig {
    fn default() -> Self {
        Self {
            max_tokens: 256,
            overlap_tokens: 32,
        }
    }
}
#[cfg(test)]
#[path = "test/impl_default_for_chunking_config.rs"]
mod tests;

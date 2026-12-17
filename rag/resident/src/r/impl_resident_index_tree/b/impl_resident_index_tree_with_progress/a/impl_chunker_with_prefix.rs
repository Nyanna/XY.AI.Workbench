use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::a::encode_chunk::encodeChunk;
use std::result::Result;
use std::string::String;
use tokenizers::Tokenizer;

impl<'a> Chunker<'a> {
    /// `cfg.max_tokens` is already capped at the model limit; the tokenizer must not truncate or pad.
    pub(crate) fn with_prefix(
        tokenizer: &'a Tokenizer,
        cfg: ChunkingConfig,
        prefix: &'a str,
    ) -> Result<Self, String> {
        let prefix_tokens = encodeChunk(tokenizer, prefix, false)?.len();
        Self::new(tokenizer, cfg, prefix_tokens, prefix)
    }
}

#[cfg(test)]
#[path = "test/impl_chunker_with_prefix.rs"]
mod tests;

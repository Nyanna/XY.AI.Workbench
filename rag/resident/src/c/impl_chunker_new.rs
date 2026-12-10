use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::a::encode_chunk::encodeChunk;
use std::convert::Into;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use tokenizers::Tokenizer;

impl<'a> Chunker<'a> {
    pub(crate) fn new(
        tokenizer: &'a Tokenizer,
        cfg: ChunkingConfig,
        prefix_tokens: usize,
        prefix: &'a str,
    ) -> Result<Self, String> {
        let special = encodeChunk(tokenizer, "", true)?
            .get_special_tokens_mask().iter().filter(|&&s| s != 0).count();
        let content_budget = cfg.max_tokens.saturating_sub(prefix_tokens.saturating_add(special));
        if content_budget == 0 {
            return Err("chunk token limit leaves no room after prefix and special tokens".into());
        }
        let reserved_prefix = if prefix.is_empty() { prefix_tokens } else { 0 };
        Ok(Self { tokenizer, cfg, prefix, reserved_prefix, content_budget })
    }
}

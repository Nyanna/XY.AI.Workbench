use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::a::encode_chunk::encodeChunk;
use std::borrow::Cow;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::borrow::Cow::Borrowed;
use std::borrow::Cow::Owned;

impl<'a> Chunker<'a> {
    pub(crate) fn fits(&self, text: &str) -> Result<bool, String> {
        let input = if self.prefix.is_empty() {
            Borrowed(text)
        } else {
            Owned(format!("{}{text}", self.prefix))
        };
        Ok(encodeChunk(self.tokenizer, &input, true)?.len().saturating_add(self.reserved_prefix)
            <= self.cfg.max_tokens)
    }
}

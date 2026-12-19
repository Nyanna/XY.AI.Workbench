use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::a::encode_chunk::encodeChunk;
use std::borrow::Cow::Borrowed;
use std::borrow::Cow::Owned;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
impl<'a> Chunker<'a> {
    pub(crate) fn encode_candidate(
        &self,
        text: &str,
    ) -> Result<Option<Vec<u32>>, String> {
        let input = if self.prefix.is_empty() {
            Borrowed(text)
        } else {
            Owned(format!("{}{text}", self.prefix))
        };
        let encoding = encodeChunk(self.tokenizer, &input, true)?;
        Ok(
            (encoding.len().saturating_add(self.reserved_prefix) <= self.cfg.max_tokens)
                .then(|| encoding.get_ids().to_vec()),
        )
    }
}

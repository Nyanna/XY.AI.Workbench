use crate::a::chunk_chunk::ChunkChunk;
use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use std::borrow::Cow;
use std::clone::Clone;
use std::option::Option::None;
use std::vec::Vec;
use tokenizers::Tokenizer;
use std::borrow::Cow::Borrowed;
use std::borrow::Cow::Owned;

pub(crate) fn chunk_text(
    text: &str,
    tokenizer: &Tokenizer,
    cfg: &ChunkingConfig,
    prefix_tokens: usize,
) -> Vec<ChunkChunk> {
    let tokenizer = if tokenizer.get_truncation().is_some() || tokenizer.get_padding().is_some() {
        let mut tokenizer = tokenizer.clone();
        tokenizer.with_padding(None);
        if tokenizer.with_truncation(None).is_err() {
            return Vec::new();
        }
        Owned(tokenizer)
    } else {
        Borrowed(tokenizer)
    };
    Chunker::new(&tokenizer, *cfg, prefix_tokens, "")
        .and_then(|chunker| chunker.split(text))
        .unwrap_or_default()
}

use crate::a::chunking_config::ChunkingConfig;
use tokenizers::Tokenizer;

pub(crate) struct Chunker<'a> {
    pub(crate) tokenizer: &'a Tokenizer,
    pub(crate) cfg: ChunkingConfig,
    pub(crate) prefix: &'a str,
    pub(crate) reserved_prefix: usize,
    pub(crate) content_budget: usize,
}

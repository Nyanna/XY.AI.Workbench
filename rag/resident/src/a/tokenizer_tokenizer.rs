use tokenizers::Tokenizer;

/// Immutable after loading.
pub(crate) struct TokenizerTokenizer {
    pub(crate) inner: Tokenizer,
    pub(crate) max_len: usize,
}

#[cfg(test)]
#[path = "test/tokenizer_tokenizer.rs"]
mod tests;

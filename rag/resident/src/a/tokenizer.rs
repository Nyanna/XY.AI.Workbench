/// Immutable after loading.
pub(crate) struct Tokenizer {
    pub(crate) inner: tokenizers::Tokenizer,
    pub(crate) max_len: usize,
}

#[cfg(test)]
#[path = "test/tokenizer.rs"]
mod tests;

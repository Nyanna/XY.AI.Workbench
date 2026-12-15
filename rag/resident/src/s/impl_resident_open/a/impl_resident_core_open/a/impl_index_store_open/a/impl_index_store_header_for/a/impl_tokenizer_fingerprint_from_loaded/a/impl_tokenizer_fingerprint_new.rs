use crate::a::tokenizer_fingerprint::TokenizerFingerprint;

impl TokenizerFingerprint {
    pub(crate) fn new(algorithm: &str, hash: u64) -> TokenizerFingerprint {
        TokenizerFingerprint(format!("{algorithm}:{hash:016x}"))
    }
}

#[cfg(test)]
#[path = "test/impl_tokenizer_fingerprint_new.rs"]
mod tests;

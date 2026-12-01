use crate::a::tokenizer_fingerprint::TokenizerFingerprint;

impl TokenizerFingerprint {
    pub(crate) fn new(algorithm: &str, hash: u64) -> TokenizerFingerprint {
        TokenizerFingerprint(format!("{algorithm}:{hash:016x}"))
    }
}

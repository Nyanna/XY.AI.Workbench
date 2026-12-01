use crate::a::tokenizer_fingerprint::TokenizerFingerprint;

impl TokenizerFingerprint {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

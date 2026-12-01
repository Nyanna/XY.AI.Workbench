use crate::e::impl_tokenizer_fingerprint_from_loaded::a::tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;

pub(crate) fn fingerprintIndex() -> TokenizerFingerprint {
    TokenizerFingerprint::new(TOKENIZER_FP_ALGORITHM, 0x2a)
}

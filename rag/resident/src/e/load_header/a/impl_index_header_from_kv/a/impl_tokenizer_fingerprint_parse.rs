use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use std::borrow::ToOwned;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option;

impl TokenizerFingerprint {
    pub(crate) fn parse(s: &str) -> Option<TokenizerFingerprint> {
        let (algorithm, hex) = s.rsplit_once(':')?;
        if algorithm.is_empty() || algorithm.contains(':') {
            return None;
        }
        let hex_ok = hex.len() == FINGERPRINT_HEX_DIGITS
            && hex.bytes().all(|b| matches!(b, b'0'..= b'9' | b'a'..= b'f'));
        hex_ok.then(|| TokenizerFingerprint(s.to_owned()))
    }
}

pub(crate) const FINGERPRINT_HEX_DIGITS: usize = 16;

#[cfg(test)]
#[path = "test/impl_tokenizer_fingerprint_parse.rs"]
mod tests;

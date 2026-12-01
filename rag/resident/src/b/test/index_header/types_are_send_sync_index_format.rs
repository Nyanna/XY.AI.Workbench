use crate::b::format_error::FormatError;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::a::mismatch::Mismatch;
use crate::a::pooling::Pooling;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncIndexFormat() {
    fn check<T: Send + Sync + 'static>() {}
    check::<IndexHeader>();
    check::<TokenizerFingerprint>();
    check::<FormatError>();
    check::<Mismatch>();
    check::<Pooling>();
    check::<HashAlgorithm>();
}

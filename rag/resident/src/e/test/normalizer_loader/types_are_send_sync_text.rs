use crate::e::normalizer_loader::NormalizerLoader;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncText() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<TextPreprocessor>();
    assert_send_sync::<NormalizerLoader>();
    assert_send_sync::<ResolvedNormalization>();
}

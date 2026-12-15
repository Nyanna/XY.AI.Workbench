use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn tokenizer_is_send_sync() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<TokenizerTokenizer>();
}

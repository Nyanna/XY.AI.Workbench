use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::c::tokenizer_loader::TokenizerLoader;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncTokenizer() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<LoadedTokenizer>();
    assert_send_sync::<TokenizerLoader>();
}

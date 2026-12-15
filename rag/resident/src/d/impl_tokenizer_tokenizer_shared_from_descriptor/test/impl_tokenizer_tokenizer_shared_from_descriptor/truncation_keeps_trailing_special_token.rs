use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use crate::d::impl_tokenizer_tokenizer_shared_from_descriptor::impl_tokenizer_tokenizer_shared_from_descriptor::tests::load_tokenizer::loadTokenizer;

#[test]
fn truncation_keeps_trailing_special_token() {
    let t = loadTokenizer(8);
    let ids = t.encode(&"word ".repeat(100)).unwrap();
    assert_eq!(ids.len(), 8);
    assert_eq!(* ids.last().unwrap(), 2);
}

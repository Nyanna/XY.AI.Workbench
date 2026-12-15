use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use crate::d::impl_tokenizer_tokenizer_shared_from_descriptor::impl_tokenizer_tokenizer_shared_from_descriptor::tests::load_tokenizer::loadTokenizer;

#[test]
fn empty_text_yields_only_special_tokens() {
    let t = loadTokenizer(512);
    assert_eq!(t.encode("").unwrap(), vec![0, 2]);
}

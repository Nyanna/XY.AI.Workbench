use crate::a::tokenizer::Tokenizer;
use crate::a::tokenizer_error::TokenizerError;
#[cfg(test)]
use crate::d::impl_tokenizer_shared_from_descriptor::impl_tokenizer_shared_from_descriptor::tests::load_tokenizer::loadTokenizer;

#[test]
fn empty_text_yields_only_special_tokens() {
    let t = loadTokenizer(512);
    assert_eq!(t.encode("").unwrap(), vec![0, 2]);
}

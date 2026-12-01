use crate::a::tokenizer::Tokenizer;
use crate::a::tokenizer_error::TokenizerError;
#[cfg(test)]
use crate::d::impl_tokenizer_shared_from_descriptor::impl_tokenizer_shared_from_descriptor::tests::load_tokenizer::loadTokenizer;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn batch_matches_single_and_preserves_order() {
    let t = loadTokenizer(16);
    assert!(t.encode_batch(& []).unwrap().is_empty());
    let texts = ["a", "hello world", "", "passage: Guten Tag"];
    let batch = t.encode_batch(&texts).unwrap();
    for (i, text) in texts.iter().enumerate() {
        assert_eq!(batch[i], t.encode(text).unwrap());
    }
}

use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use crate::d::impl_tokenizer_tokenizer_shared_from_descriptor::impl_tokenizer_tokenizer_shared_from_descriptor::tests::model_dir_tokenizer::model_dirTokenizer;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn encode_adds_special_tokens_and_is_deterministic() {
    let d = ModelDescriptor::e5_small_default(&model_dirTokenizer(), DTypeD::F32);
    let t = TokenizerTokenizer::shared_from_descriptor(&d).unwrap();
    assert_eq!(t.max_len(), 512);
    let a = t.encode("query: hello world").unwrap();
    assert_eq!(a, t.encode("query: hello world").unwrap());
    assert_eq!(a[0], 0);
    assert_eq!(* a.last().unwrap(), 2);
    assert!(a.iter().all(|& i | (i as usize) < t.vocab_size()));
}

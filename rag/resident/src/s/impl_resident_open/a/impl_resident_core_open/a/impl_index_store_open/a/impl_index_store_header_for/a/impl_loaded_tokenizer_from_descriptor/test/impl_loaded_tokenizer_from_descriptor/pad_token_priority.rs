use tokenizers::PaddingParams;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::loaded_tokenizer_fn::loadedTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::word_level_tokenizer::word_levelTokenizer;
use std::default::Default;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn pad_token_priority() {
    let both = [("[UNK]", 0), ("[PAD]", 1), ("<pad>", 4)];
    let t = loadedTokenizer(word_levelTokenizer(&both, "null"), 4);
    assert_eq!((t.pad_token(), t.pad_token_id()), ("<pad>", 4));
    let mut configured = word_levelTokenizer(&both, "null");
    configured
        .with_padding(
            Some(PaddingParams {
                pad_id: 1,
                pad_token: "[PAD]".to_string(),
                ..Default::default()
            }),
        );
    let t = loadedTokenizer(configured, 4);
    assert_eq!((t.pad_token(), t.pad_token_id()), ("[PAD]", 1));
    assert!(t.tokenizer().get_padding().is_none());
    let t = loadedTokenizer(baseTokenizer(), 4);
    assert_eq!((t.pad_token(), t.pad_token_id()), ("[PAD]", 1));
}

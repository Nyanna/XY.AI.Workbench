use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::loaded_tokenizer_fn::loadedTokenizer;
use std::default::Default;

#[test]
fn default_normalization_leaves_tokenizer_untouched() {
    let plain = loadedTokenizer(baseTokenizer(), 4);
    let applied = loadedTokenizer(baseTokenizer(), 4)
        .with_normalization(ResolvedNormalization::default())
        .unwrap();
    assert_eq!(
        plain.tokenizer().to_string(false).unwrap(), applied.tokenizer().to_string(false)
        .unwrap()
    );
    assert_eq!(applied.normalization(), ResolvedNormalization::default());
}

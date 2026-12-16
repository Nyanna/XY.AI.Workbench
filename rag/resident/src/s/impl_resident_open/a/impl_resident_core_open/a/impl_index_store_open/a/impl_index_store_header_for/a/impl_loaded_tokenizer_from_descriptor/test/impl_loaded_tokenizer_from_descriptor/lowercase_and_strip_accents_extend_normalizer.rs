use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::unicode_form::UnicodeForm;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::ids_tokenizer::idsTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::loaded_tokenizer_fn::loadedTokenizer;

#[test]
fn lowercase_and_strip_accents_extend_normalizer() {
    let n = ResolvedNormalization {
        unicode_form: UnicodeForm::None,
        lowercase: true,
        strip_accents: true,
    };
    let t = loadedTokenizer(baseTokenizer(), 4);
    assert_eq!(idsTokenizer(& t, "Caf\u{e9}"), vec![0]);
    let t = t.with_normalization(n).unwrap();
    assert_eq!(idsTokenizer(& t, "Caf\u{e9}"), vec![4]);
    assert_eq!(t.normalization(), n);
}

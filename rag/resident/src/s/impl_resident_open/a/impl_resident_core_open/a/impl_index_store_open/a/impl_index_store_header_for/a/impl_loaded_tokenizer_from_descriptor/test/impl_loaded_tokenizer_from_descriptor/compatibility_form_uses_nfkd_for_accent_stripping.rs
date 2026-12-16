use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::unicode_form::UnicodeForm;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::loaded_tokenizer_fn::loadedTokenizer;

#[test]
fn compatibility_form_uses_nfkd_for_accent_stripping() {
    let n = ResolvedNormalization {
        unicode_form: UnicodeForm::Nfkc,
        lowercase: false,
        strip_accents: true,
    };
    let json = loadedTokenizer(baseTokenizer(), 4)
        .with_normalization(n)
        .unwrap()
        .tokenizer()
        .to_string(false)
        .unwrap();
    let nfkd = json.find("\"type\":\"NFKD\"").unwrap();
    let strip = json.find("\"type\":\"StripAccents\"").unwrap();
    let nfkc = json.find("\"type\":\"NFKC\"").unwrap();
    assert!(nfkd < strip && strip < nfkc);
}

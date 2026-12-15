use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::unicode_form::UnicodeForm;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::loaded_tokenizer_fn::loadedTokenizer;
use crate::a::unicode_form::UnicodeForm::Nfkc;

#[test]
fn compatibility_form_uses_nfkd_for_accent_stripping() {
    let n = ResolvedNormalization {
        unicode_form: Nfkc,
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

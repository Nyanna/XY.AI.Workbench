#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_vocab::BASE_VOCAB;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::unicode_form::UnicodeForm;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::loaded_tokenizer_fn::loadedTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::word_level_tokenizer::word_levelTokenizer;

#[test]
fn extension_steps_precede_existing_normalizer() {
    let strip = "{\"type\":\"Strip\",\"strip_left\":true,\"strip_right\":true}";
    let t = loadedTokenizer(word_levelTokenizer(&BASE_VOCAB, strip), 4);
    let n = ResolvedNormalization {
        unicode_form: UnicodeForm::Nfc,
        lowercase: true,
        strip_accents: false,
    };
    let json = t.with_normalization(n).unwrap().tokenizer().to_string(false).unwrap();
    let lower = json.find("\"type\":\"Lowercase\"").unwrap();
    let nfc = json.find("\"type\":\"NFC\"").unwrap();
    let existing = json.find("\"type\":\"Strip\"").unwrap();
    assert!(lower < nfc && nfc < existing);
}

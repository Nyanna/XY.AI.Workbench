use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::unicode_form::UnicodeForm;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_tokenizer::baseTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::ids_tokenizer::idsTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::loaded_tokenizer_fn::loadedTokenizer;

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

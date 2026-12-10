use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_tokenizer::baseTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::loaded_tokenizer_fn::loadedTokenizer;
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

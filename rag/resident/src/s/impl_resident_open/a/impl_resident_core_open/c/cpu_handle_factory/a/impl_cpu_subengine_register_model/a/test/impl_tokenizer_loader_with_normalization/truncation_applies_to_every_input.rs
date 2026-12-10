use crate::c::loaded_tokenizer::LoadedTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_tokenizer::baseTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::ids_tokenizer::idsTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::loaded_tokenizer_fn::loadedTokenizer;

#[test]
fn truncation_applies_to_every_input() {
    let t = loadedTokenizer(baseTokenizer(), 2);
    assert_eq!(idsTokenizer(& t, "hello world hello world").len(), 2);
    assert_eq!(idsTokenizer(& t, "hello").len(), 1);
}

use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::resource_loader::ResourceLoader;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_tokenizer::baseTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::ids_tokenizer::idsTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::schema::schema;
use std::string::ToString;

#[test]
fn loader_from_tokenizer_builds_independent_values() {
    let loader = TokenizerLoader::from_tokenizer(baseTokenizer(), "mem".to_string(), schema(), 3);
    let a = loader.load().unwrap();
    let b = loader.load().unwrap();
    assert_eq!(a.id(), "mem");
    assert_eq!(b.max_seq_len(), 3);
    assert_eq!(idsTokenizer(& a, "hello world hello world"), idsTokenizer(& b, "hello world hello world"));
}

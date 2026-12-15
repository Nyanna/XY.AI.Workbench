use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::resource_loader::ResourceLoader;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::ids_tokenizer::idsTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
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

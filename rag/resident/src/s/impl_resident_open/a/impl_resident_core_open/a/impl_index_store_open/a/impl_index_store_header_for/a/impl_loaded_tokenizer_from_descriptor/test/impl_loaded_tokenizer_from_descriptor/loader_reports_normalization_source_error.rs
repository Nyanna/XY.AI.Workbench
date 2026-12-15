use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::fixed_source::FixedSource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn loader_reports_normalization_source_error() {
    let loader = TokenizerLoader::from_tokenizer(baseTokenizer(), "mem".to_string(), schema(), 4)
        .with_normalization(Arc::new(FixedSource(Err("nope".to_string()))));
    assert_eq!(
        loader.load().unwrap_err(), "Normalisierung abgelehnt (Tokenizer mem): nope"
    );
}

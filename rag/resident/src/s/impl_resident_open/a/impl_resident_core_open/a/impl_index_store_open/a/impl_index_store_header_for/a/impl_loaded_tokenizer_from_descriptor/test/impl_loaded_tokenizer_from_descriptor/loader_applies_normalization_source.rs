use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::fixed_source::FixedSource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::unicode_form::UnicodeForm;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::ids_tokenizer::idsTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn loader_applies_normalization_source() {
    let n = ResolvedNormalization {
        unicode_form: UnicodeForm::None,
        lowercase: true,
        strip_accents: false,
    };
    let loader = TokenizerLoader::from_tokenizer(baseTokenizer(), "mem".to_string(), schema(), 4)
        .with_normalization(Arc::new(FixedSource(Ok(n))));
    let t = loader.load().unwrap();
    assert_eq!(t.normalization(), n);
    assert_eq!(idsTokenizer(& t, "HELLO"), vec![2]);
}

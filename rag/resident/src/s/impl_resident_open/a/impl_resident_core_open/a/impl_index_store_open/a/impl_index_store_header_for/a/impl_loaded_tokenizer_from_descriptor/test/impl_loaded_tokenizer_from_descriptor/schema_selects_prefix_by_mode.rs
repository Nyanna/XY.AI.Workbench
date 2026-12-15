use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;

#[test]
fn schema_selects_prefix_by_mode() {
    let s = schema();
    assert_eq!(s.prefix(EmbedMode::Query), "query: ");
    assert_eq!(s.prefix(EmbedMode::Passage), "passage: ");
}

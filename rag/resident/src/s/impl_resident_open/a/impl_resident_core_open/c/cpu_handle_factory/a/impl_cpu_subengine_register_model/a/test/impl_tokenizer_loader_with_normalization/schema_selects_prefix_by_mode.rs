use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::a::tokenizer_schema::TokenizerSchema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::schema::schema;

#[test]
fn schema_selects_prefix_by_mode() {
    let s = schema();
    assert_eq!(s.prefix(EmbedMode::Query), "query: ");
    assert_eq!(s.prefix(EmbedMode::Passage), "passage: ");
}

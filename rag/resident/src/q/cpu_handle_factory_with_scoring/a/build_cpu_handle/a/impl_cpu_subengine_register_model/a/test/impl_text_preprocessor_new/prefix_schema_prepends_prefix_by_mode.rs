use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::identity::identity;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Passage;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::Prefix;

#[test]
fn prefix_schema_prepends_prefix_by_mode() {
    let t = loadedText(16);
    let schema = Prefix;
    let q = encode_texts(&t, &identity(), &schema, &["hello"], Query)
        .unwrap();
    assert_eq!(q, vec![vec![4, 6, 2]]);
    let p = encode_texts(&t, &identity(), &schema, &["world"], Passage)
        .unwrap();
    assert_eq!(p, vec![vec![5, 6, 3]]);
}

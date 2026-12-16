use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::identity::identity;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::Prefix;

#[test]
fn truncation_limits_to_max_seq_len() {
    let t = loadedText(3);
    let out = encode_texts(
            &t,
            &identity(),
            &Prefix,
            &["hello world hello world"],
            Query,
        )
        .unwrap();
    assert_eq!(out, vec![vec![4, 6, 2]]);
}

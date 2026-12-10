use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::identity::identity;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;

#[test]
fn truncation_limits_to_max_seq_len() {
    let t = loadedText(3);
    let out = encode_texts(
            &t,
            &identity(),
            &EncodingSchema::Prefix,
            &["hello world hello world"],
            EmbedMode::Query,
        )
        .unwrap();
    assert_eq!(out, vec![vec![4, 6, 2]]);
}

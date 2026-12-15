use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::identity::identity;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;
use std::ops::Index;
use std::string::ToString;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Passage;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::Prefix;

#[test]
fn result_keeps_input_order_and_accepts_owned_strings() {
    let t = loadedText(16);
    let texts = vec![
        "hello world hello".to_string(), "world".to_string(), "hello".to_string()
    ];
    let out = encode_texts(
            &t,
            &identity(),
            &Prefix,
            &texts,
            Passage,
        )
        .unwrap();
    assert_eq!(out.len(), 3);
    assert_eq!(out[0], vec![5, 6, 2, 3, 2]);
    assert_eq!(out[1], vec![5, 6, 3]);
    assert_eq!(out[2], vec![5, 6, 2]);
}

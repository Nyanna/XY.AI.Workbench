use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::q::cpu_handle_factory_with_scoring::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::config_text::configText;
use crate::f::encode_and_batch::encode_and_batch::encode_and_batch;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::q::cpu_handle_factory_with_scoring::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::identity::identity;
use crate::q::cpu_handle_factory_with_scoring::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;

#[test]
fn empty_input_is_error() {
    let t = loadedText(16);
    let texts: [&str; 0] = [];
    let err = encode_texts(
            &t,
            &identity(),
            &EncodingSchema::Prefix,
            &texts,
            EmbedMode::Query,
        )
        .unwrap_err();
    assert_eq!(err, TextEncodingError::NoInputTexts);
    let err = encode_and_batch(
        &t,
        &identity(),
        &EncodingSchema::Prefix,
        &texts,
        EmbedMode::Query,
        &configText(),
        )
        .unwrap_err();
    assert_eq!(err, TextEncodingError::NoInputTexts);
}

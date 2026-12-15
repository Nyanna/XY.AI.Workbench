use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::failing_text_encoding::FailingTextEncoding;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::normalize_error::NormalizeError;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::config_text::configText;
use crate::f::encode_and_batch::encode_and_batch::encode_and_batch;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::Prefix;

#[test]
fn normalizer_failure_is_passed_through() {
    let t = loadedText(16);
    let pre = TextPreprocessor::new(Some(Arc::new(FailingTextEncoding)));
    let err = encode_texts(
            &t,
            &pre,
            &Prefix,
            &["hello", "bad text"],
            Query,
        )
        .unwrap_err();
    assert_eq!(err, TextEncodingError::Normalize(NormalizeError("boom".to_string())));
    let err = encode_and_batch(
        &t,
        &pre,
        &Prefix,
        &["bad"],
        Query,
        &configText(),
        )
        .unwrap_err();
    assert_eq!(err, TextEncodingError::Normalize(NormalizeError("boom".to_string())));
}

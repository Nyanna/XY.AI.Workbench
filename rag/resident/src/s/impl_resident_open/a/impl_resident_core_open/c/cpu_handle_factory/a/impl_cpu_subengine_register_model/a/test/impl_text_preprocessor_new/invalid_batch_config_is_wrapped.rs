use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::pad_text::PADText;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::f::encode_and_batch::encode_and_batch::encode_and_batch;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::identity::identity;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;

#[test]
fn invalid_batch_config_is_wrapped() {
    let t = loadedText(16);
    let cfg = BatchConfig {
        token_budget: 0,
        max_seq_len: 32,
        pad_token_id: PADText,
    };
    let err = encode_and_batch(
            &t,
            &identity(),
            &EncodingSchema::Prefix,
            &["hello"],
            EmbedMode::Query,
            &cfg,
        )
        .unwrap_err();
    assert_eq!(err, TextEncodingError::Batch(BatchErrorBatching::InvalidConfig));
}

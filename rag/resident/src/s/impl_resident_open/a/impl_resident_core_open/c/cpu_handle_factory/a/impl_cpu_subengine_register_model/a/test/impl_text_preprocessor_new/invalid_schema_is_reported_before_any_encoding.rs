use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::failing_text_encoding::FailingTextEncoding;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::multi_with_markers::multi_with_markers;
use crate::a::encoding_error::EncodingError as SchemaError;
use std::option::Option::Some;
use std::sync::Arc;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;

#[test]
fn invalid_schema_is_reported_before_any_encoding() {
    let t = loadedText(16);
    let pre = TextPreprocessor::new(Some(Arc::new(FailingTextEncoding)));
    for schema in [
        multi_with_markers("Q", "P", 0, 4),
        multi_with_markers("Q", "P", 4, 0),
    ] {
        let err = encode_texts(&t, &pre, &schema, &["bad"], Query)
            .unwrap_err();
        assert!(
            matches!(err, TextEncodingError::Schema(SchemaError::InvalidSchema { .. }))
        );
    }
}

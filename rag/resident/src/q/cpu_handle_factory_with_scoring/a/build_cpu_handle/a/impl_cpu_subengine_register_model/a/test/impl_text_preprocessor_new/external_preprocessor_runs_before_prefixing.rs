use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text_encoding::UpperTextEncoding;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Passage;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::Prefix;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn external_preprocessor_runs_before_prefixing() {
    let t = loadedText(16);
    let pre = TextPreprocessor::new(Some(Arc::new(UpperTextEncoding)));
    let out = encode_texts(
            &t,
            &pre,
            &Prefix,
            &["HELLO"],
            Passage,
        )
        .unwrap();
    assert_eq!(out, vec![vec![5, 6, 2]]);
}

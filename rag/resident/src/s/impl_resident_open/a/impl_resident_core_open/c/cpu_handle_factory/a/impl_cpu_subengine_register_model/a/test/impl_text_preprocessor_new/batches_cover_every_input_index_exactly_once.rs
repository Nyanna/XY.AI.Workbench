use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::pad_text::PADText;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::b::build_batches::build_batches;
use crate::f::encode_and_batch::encode_and_batch::encode_and_batch;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::identity::identity;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;
use std::iter::Iterator;
use std::string::String;
use std::vec::Vec;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Passage;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::Prefix;

#[test]
fn batches_cover_every_input_index_exactly_once() {
    let t = loadedText(64);
    let texts: Vec<String> = (0..7).map(|i| "hello ".repeat(i + 1)).collect();
    let ids = encode_texts(
            &t,
            &identity(),
            &Prefix,
            &texts,
            Passage,
        )
        .unwrap();
    let cfg = BatchConfig {
        token_budget: 64,
        max_seq_len: 64,
        pad_token_id: PADText,
    };
    let batches = encode_and_batch(
            &t,
            &identity(),
            &Prefix,
            &texts,
            Passage,
            &cfg,
        )
        .unwrap();
    assert_eq!(batches, build_batches(& ids, & cfg).unwrap());
    let mut seen: Vec<u32> = batches
        .iter()
        .flat_map(|b| b.positions().to_vec())
        .collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..7).collect::< Vec < u32 >> ());
}

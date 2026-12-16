use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::mask_text::MASKText;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::config_text::configText;
use crate::f::encode_and_batch::encode_and_batch::encode_and_batch;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::identity::identity;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::loaded_text::loadedText;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::multi::multi;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn padded_query_positions_stay_attended_in_batches() {
    let t = loadedText(16);
    let batches = encode_and_batch(
        &t,
        &identity(),
        &multi(5),
        &["hello"],
        Query,
        &configText(),
        )
        .unwrap();
    assert_eq!(batches.len(), 1);
    let b = &batches[0];
    assert_eq!(& b.input_ids() [..5], & [7, 2, MASKText, MASKText, MASKText]);
    assert_eq!(& b.attention_mask() [..5], & [1, 1, 1, 1, 1]);
    assert_eq!(b.attention_mask().iter().sum::< u32 > (), 5);
}

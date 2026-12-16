use crate::a::batch::Batch;
use crate::a::batch_config::BatchConfig;
use crate::a::batch_error_batching::BatchErrorBatching;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::b::build_batches::build_batches;
use crate::f::encode_and_batch::b::encode_texts::encode_texts::encode_texts;
use crate::b::text_encoding_error::TextEncodingError::Batch as TextEncodingErrorBatch;
use log::debug;
use std::convert::AsRef;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// `encode_texts`, then `build_batches`. Rows map to input indices via `Batch::positions()`.
pub(crate) fn encode_and_batch<S: AsRef<str>>(
    tokenizer: &LoadedTokenizer,
    preprocessor: &TextPreprocessor,
    schema: &EncodingSchema,
    texts: &[S],
    mode: EmbedMode,
    batch_config: &BatchConfig,
) -> Result<Vec<Batch>, TextEncodingError> {
    let ids = encode_texts(tokenizer, preprocessor, schema, texts, mode)?;
    let batches = build_batches(&ids, batch_config).map_err(TextEncodingErrorBatch)?;
    debug!("built batches: count={}", batches.len());
    Ok(batches)
}

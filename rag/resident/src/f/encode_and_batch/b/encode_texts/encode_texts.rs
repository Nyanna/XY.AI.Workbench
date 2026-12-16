use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::normalize_error::NormalizeError;
use crate::b::text_encoding_error::TextEncodingError;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::b::text_encoding_error::TextEncodingError::NoInputTexts;
use crate::b::text_encoding_error::TextEncodingError::Normalize;
use crate::b::text_encoding_error::TextEncodingError::Schema;
use log::debug;
use log::trace;
use std::convert::AsRef;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

/// Normalizes and encodes all texts with `schema`. `result[i]` belongs to `texts[i]`.
/// The attention mask of every sequence is all ones, so the ids alone are sufficient
/// input for `build_batches`.
pub(crate) fn encode_texts<S: AsRef<str>>(
    tokenizer: &LoadedTokenizer,
    preprocessor: &TextPreprocessor,
    schema: &EncodingSchema,
    texts: &[S],
    mode: EmbedMode,
) -> Result<Vec<Vec<u32>>, TextEncodingError> {
    if texts.is_empty() {
        return Err(NoInputTexts);
    }
    schema.validate().map_err(Schema)?;
    let mut ids: Vec<Vec<u32>> = Vec::with_capacity(texts.len());
    for text in texts {
        let normalized = preprocessor
            .apply(text.as_ref())
            .map_err(Normalize)?;
        let sequence = schema
            .encode(tokenizer, &normalized, mode)
            .map_err(Schema)?;
        ids.push(sequence.ids);
    }
    debug!("encoded texts: mode={:?} texts={}", mode, texts.len());
    trace!("longest sequence: {}", ids.iter().map(Vec::len).max().unwrap_or(0));
    Ok(ids)
}

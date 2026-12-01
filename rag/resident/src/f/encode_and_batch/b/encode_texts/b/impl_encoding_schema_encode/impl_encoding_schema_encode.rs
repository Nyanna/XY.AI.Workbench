use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::multi_vector_schema::MultiVectorSchema;
use crate::a::tokenizer_schema::TokenizerSchema;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl EncodingSchema {
    /// Encodes one text. Calls `validate()` first.
    pub(crate) fn encode(
        &self,
        tokenizer: &LoadedTokenizer,
        text: &str,
        mode: EmbedMode,
    ) -> Result<EncodedSequence, EncodingError> {
        self.validate()?;
        let lead = match self {
            EncodingSchema::Prefix => tokenizer.schema().prefix(mode).to_string(),
            EncodingSchema::MultiVector(mv) => {
                let marker = match mode {
                    EmbedMode::Query => &mv.query_marker,
                    EmbedMode::Passage => &mv.document_marker,
                };
                if marker.is_empty() { String::new() } else { format!("{marker} ") }
            }
        };
        let encoding = tokenizer
            .tokenizer()
            .encode(format!("{lead}{text}"), true)
            .map_err(|e| EncodingError::Tokenize {
                cause: e.to_string(),
            })?;
        let ids = encoding.get_ids();
        let special = encoding.get_special_tokens_mask();
        let ids = match self {
            EncodingSchema::Prefix => ids.to_vec(),
            EncodingSchema::MultiVector(mv) => {
                match mode {
                    EmbedMode::Query => {
                        let mut out = cut(ids.to_vec(), special, mv.max_query_len);
                        out.resize(mv.max_query_len, mv.mask_token_id);
                        out
                    }
                    EmbedMode::Passage => {
                        let pad = tokenizer.pad_token_id();
                        let (kept, kept_special): (Vec<u32>, Vec<u32>) = ids
                            .iter()
                            .zip(special.iter())
                            .filter(|(id, _)| **id != pad)
                            .map(|(id, s)| (*id, *s))
                            .unzip();
                        cut(kept, &kept_special, mv.max_document_len)
                    }
                }
            }
        };
        let attention_mask = vec![1; ids.len()];
        Ok(EncodedSequence {
            ids,
            attention_mask,
        })
    }
}

/// Keeps the first `n` ids. A special last token is preserved as the final element.
pub(crate) fn cut(mut ids: Vec<u32>, special: &[u32], n: usize) -> Vec<u32> {
    if ids.len() <= n {
        return ids;
    }
    let last_is_special = n >= 1 && special.last() == Some(&1);
    let last = ids[ids.len() - 1];
    ids.truncate(n);
    if last_is_special {
        ids[n - 1] = last;
    }
    ids
}

#[cfg(test)]
#[path = "test/impl_encoding_schema_encode.rs"]
mod tests;

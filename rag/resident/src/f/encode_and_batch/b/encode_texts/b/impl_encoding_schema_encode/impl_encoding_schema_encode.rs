use crate::a::encoding_error::EncodingError::Tokenize;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Passage;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode::Query;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::MultiVector;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema::Prefix;
use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::f::encode_and_batch::b::encode_texts::a::encoded_sequence::EncodedSequence;
use crate::a::encoding_error::EncodingError;
use crate::f::encode_and_batch::a::encoding_schema::EncodingSchema;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::multi_vector_schema::MultiVectorSchema;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::cut_fn::cut;
use std::iter::Iterator;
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
            Prefix => tokenizer.schema().prefix(mode).to_string(),
            MultiVector(mv) => {
                let marker = match mode {
                    Query => &mv.query_marker,
                    Passage => &mv.document_marker,
                };
                if marker.is_empty() { String::new() } else { format!("{marker} ") }
            }
        };
        let encoding = tokenizer
            .tokenizer()
            .encode(format!("{lead}{text}"), true)
            .map_err(|e| Tokenize {
                cause: e.to_string(),
            })?;
        let ids = encoding.get_ids();
        let special = encoding.get_special_tokens_mask();
        let ids = match self {
            Prefix => ids.to_vec(),
            MultiVector(mv) => {
                match mode {
                    Query => {
                        let mut out = cut(ids.to_vec(), special, mv.max_query_len);
                        out.resize(mv.max_query_len, mv.mask_token_id);
                        out
                    }
                    Passage => {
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

#[cfg(test)]
#[path = "test/impl_encoding_schema_encode.rs"]
mod tests;

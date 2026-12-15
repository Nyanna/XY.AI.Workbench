use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::c::extend_normalizer::extend_normalizer;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use tokenizers::Tokenizer;
use tokenizers::TruncationDirection;
use tokenizers::TruncationParams;
use tokenizers::TruncationStrategy;
use crate::a::tokenizer_load_error::TokenizerLoadError::NoPadToken;
use crate::a::tokenizer_load_error::TokenizerLoadError::Truncation;
use tokenizers::TruncationDirection::Right;
use tokenizers::TruncationStrategy::LongestFirst;

impl LoadedTokenizer {
    pub(crate) fn assemble(
        mut tokenizer: Tokenizer,
        id: String,
        schema: TokenizerSchema,
        max_seq_len: usize,
        normalization: Option<ResolvedNormalization>,
    ) -> Result<Self, TokenizerLoadError> {
        let normalization = normalization.unwrap_or_default();
        extend_normalizer(&mut tokenizer, &id, normalization)?;
        let (pad_token, pad_token_id) = find_pad_token(&tokenizer)
            .ok_or_else(|| NoPadToken {
                id: id.clone(),
            })?;
        tokenizer.with_padding(None);
        if max_seq_len == 0 {
            return Err(Truncation {
                id,
                cause: "max_seq_len must be greater than zero".to_string(),
            });
        }
        tokenizer
            .with_truncation(
                Some(TruncationParams {
                    max_length: max_seq_len,
                    strategy: LongestFirst,
                    direction: Right,
                    stride: 0,
                }),
            )
            .map_err(|e| Truncation {
                id: id.clone(),
                cause: e.to_string(),
            })?;
        Ok(Self {
            tokenizer,
            id,
            schema,
            max_seq_len,
            pad_token,
            pad_token_id,
            normalization,
        })
    }
}

pub(crate) const PAD_TOKEN_CANDIDATES: [&str; 2] = ["<pad>", "[PAD]"];

pub(crate) fn find_pad_token(tokenizer: &Tokenizer) -> Option<(String, u32)> {
    if let Some(padding) = tokenizer.get_padding() {
        return Some((padding.pad_token.clone(), padding.pad_id));
    }
    PAD_TOKEN_CANDIDATES
        .iter()
        .find_map(|token| {
            tokenizer.token_to_id(token).map(|id| ((*token).to_string(), id))
        })
}

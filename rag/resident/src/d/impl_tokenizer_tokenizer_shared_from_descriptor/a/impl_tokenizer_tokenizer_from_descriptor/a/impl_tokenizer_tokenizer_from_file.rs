use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use tokenizers::PaddingParams;
use tokenizers::TruncationDirection;
use tokenizers::TruncationParams;
use tokenizers::TruncationStrategy;

impl TokenizerTokenizer {
    pub(crate) fn from_file(path: &Path, max_len: usize) -> Result<TokenizerTokenizer, TokenizerError> {
        if max_len == 0 {
            return Err(TokenizerError::InvalidConfig {
                reason: "max_len must be greater than zero".to_string(),
            });
        }
        let load_err = |reason: String| TokenizerError::Load {
            path: path.to_path_buf(),
            reason,
        };
        let mut inner = tokenizers::Tokenizer::from_file(path)
            .map_err(|e| load_err(e.to_string()))?;
        inner
            .with_truncation(
                Some(TruncationParams {
                    max_length: max_len,
                    strategy: TruncationStrategy::LongestFirst,
                    stride: 0,
                    direction: TruncationDirection::Right,
                }),
            )
            .map_err(|e| load_err(e.to_string()))?;
        inner.with_padding(None::<PaddingParams>);
        Ok(TokenizerTokenizer { inner, max_len })
    }
}

#[cfg(test)]
#[path = "test/impl_tokenizer_tokenizer_from_file.rs"]
mod tests;

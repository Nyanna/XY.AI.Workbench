use crate::a::tokenizer_error::TokenizerError::Encode;
use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

impl TokenizerTokenizer {
    pub(crate) fn encode_batch(&self, texts: &[&str]) -> Result<Vec<Vec<u32>>, TokenizerError> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let encodings = self
            .inner
            .encode_batch(texts.to_vec(), true)
            .map_err(|e| Encode {
                reason: e.to_string(),
            })?;
        Ok(
            encodings
                .into_iter()
                .map(|e| {
                    let mut ids = e.get_ids().to_vec();
                    ids.truncate(self.max_len);
                    ids
                })
                .collect(),
        )
    }
}

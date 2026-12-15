use crate::a::tokenizer::TokenizerTokenizer;
use crate::a::tokenizer_error::TokenizerError;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;
use crate::a::tokenizer_error::TokenizerError::Encode;

impl TokenizerTokenizer {
    pub(crate) fn encode(&self, text: &str) -> Result<Vec<u32>, TokenizerError> {
        let encoding = self
            .inner
            .encode(text, true)
            .map_err(|e| Encode {
                reason: e.to_string(),
            })?;
        let mut ids = encoding.get_ids().to_vec();
        ids.truncate(self.max_len);
        Ok(ids)
    }
}

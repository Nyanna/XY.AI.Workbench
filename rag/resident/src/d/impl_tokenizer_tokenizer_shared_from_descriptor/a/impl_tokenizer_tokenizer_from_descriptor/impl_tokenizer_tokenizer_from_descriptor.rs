use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::a::tokenizer_error::TokenizerError;
use crate::a::tokenizer_tokenizer::TokenizerTokenizer;
use crate::a::tokenizer_error::TokenizerError::InvalidConfig;
use std::convert::From;
use std::option::Option::None;
use std::option::Option::Some;
use std::path::PathBuf;
use std::result::Result::Err;
use std::result::Result;
use std::string::ToString;

impl TokenizerTokenizer {
    pub(crate) fn from_descriptor(
        descriptor: &ModelDescriptor,
    ) -> Result<TokenizerTokenizer, TokenizerError> {
        if descriptor.max_seq_len == 0 {
            return Err(InvalidConfig {
                reason: "max_seq_len must be greater than zero".to_string(),
            });
        }
        let path = match descriptor.config_path.parent() {
            Some(dir) => dir.join(TOKENIZER_FILE_NAME),
            None => PathBuf::from(TOKENIZER_FILE_NAME),
        };
        Self::from_file(&path, descriptor.max_seq_len)
    }
}

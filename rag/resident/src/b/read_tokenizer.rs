use crate::a::tokenizer_load_error::TokenizerLoadError::Load;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use std::path::Path;
use std::result::Result;
use std::string::ToString;
use tokenizers::Tokenizer;

pub(crate) fn read_tokenizer(path: &Path) -> Result<Tokenizer, TokenizerLoadError> {
    Tokenizer::from_file(path)
        .map_err(|e| Load {
            path: path.to_path_buf(),
            cause: e.to_string(),
        })
}

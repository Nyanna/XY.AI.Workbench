use std::path::PathBuf;
use std::string::String;
use tokenizers::Tokenizer;

pub(crate) enum TokenizerSource {
    File(PathBuf),
    Loaded { tokenizer: Tokenizer, id: String },
}

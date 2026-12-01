use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::path::PathBuf;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TokenizerLoadError {
    Load { path: PathBuf, cause: String },
    NoPadToken { id: String },
    Truncation { id: String, cause: String },
    Normalization { id: String, cause: String },
}

#[cfg(test)]
#[path = "test/tokenizer_load_error.rs"]
mod tests;

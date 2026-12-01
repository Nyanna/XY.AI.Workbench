use std::path::PathBuf;
use std::string::String;

#[derive(Debug)]
pub(crate) enum TokenizerError {
    Load { path: PathBuf, reason: String },
    Encode { reason: String },
    InvalidConfig { reason: String },
}

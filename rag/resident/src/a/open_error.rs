use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::path::PathBuf;
use std::string::String;
use thiserror::Error;
use thiserror::__private21::AsDisplay;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum OpenError {
    #[error("Index nicht verfügbar: {path}: {cause}")]
    Unavailable { path: PathBuf, cause: String },
}

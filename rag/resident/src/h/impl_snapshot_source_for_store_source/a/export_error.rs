use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("export failed: {0}")]
pub(crate) struct ExportError(pub(crate) String);

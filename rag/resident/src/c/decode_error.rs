use crate::b::format_error::FormatError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use thiserror::Error;
use thiserror::__private21::AsDisplay;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum DecodeError {
    #[error("unreadable file: {0}")]
    Footer(String),
    #[error("{0}")]
    Format(FormatError),
    #[error("invalid data: {0}")]
    Data(String),
    #[error("checksum mismatch at row {row} (entry {entry_id}): stored {stored:016x}, computed {computed:016x}")]
    Checksum {
        row: u64,
        entry_id: u64,
        stored: u64,
        computed: u64,
    },
}

#[cfg(test)]
#[path = "test/decode_error.rs"]
mod tests;

use crate::a::open_error::OpenError;
use crate::a::stamp_error::StampError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use thiserror::Error;
use thiserror::__private21::AsDisplay;
use thiserror::__private21::AsDynError;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum EntryError {
    #[error("Schema-Fehler: erwartet {expected} Bytes, gefunden {found}")]
    Schema { expected: usize, found: usize },
    #[error("invalid payload: {0}")]
    Meta(String),
    #[error(transparent)]
    Unavailable(#[from] OpenError),
    #[error(transparent)]
    Stamp(#[from] StampError),
}

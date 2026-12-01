use crate::a::entry_id::EntryId;
use crate::a::open_error::OpenError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use thiserror::Error;
use thiserror::__private21::AsDisplay;
use thiserror::__private21::AsDynError;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum VerifyError {
    #[error("Verifikation fehlgeschlagen bei Entry {entry:?}: {cause}")]
    Entry { entry: EntryId, cause: String },
    #[error(transparent)]
    Unavailable(#[from] OpenError),
    #[error("Verifikation fehlgeschlagen: {0}")]
    Other(String),
}

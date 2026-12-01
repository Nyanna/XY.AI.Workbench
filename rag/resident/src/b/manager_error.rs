use crate::a::index_id::IndexId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ManagerError {
    IndexUnavailable { index_id: IndexId },
    InitFailed { index_id: IndexId, reason: String },
}

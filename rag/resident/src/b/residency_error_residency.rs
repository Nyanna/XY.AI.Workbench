use crate::a::index_id::IndexId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResidencyErrorResidency {
    UnknownIndex(IndexId),
    AlreadyRegistered(IndexId),
    InvalidSpec,
    Backend(String),
}

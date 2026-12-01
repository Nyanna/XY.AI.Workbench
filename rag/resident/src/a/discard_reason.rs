use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DiscardReason {
    Failed(String),
    NonFinite,
    ExceedsMax,
    Other(String),
}

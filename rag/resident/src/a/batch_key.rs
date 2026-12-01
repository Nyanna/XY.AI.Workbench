use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

/// Compatibility class: same index or model (and operation kind) that can share a batch.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct BatchKey(pub(crate) String);

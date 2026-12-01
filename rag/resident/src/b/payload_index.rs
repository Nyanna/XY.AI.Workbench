use crate::a::shared_bytes::SharedBytes;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;

/// Shared payload as read. Both parts are empty for a missing entry.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct PayloadIndex {
    pub(crate) vector: SharedBytes,
    pub(crate) meta: SharedBytes,
}

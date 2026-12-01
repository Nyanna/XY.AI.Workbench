use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::vec::Vec;

/// Copy of the entry bytes (not shared). A missing entry yields both parts empty.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct OwnedPayload {
    pub(crate) vector: Vec<u8>,
    pub(crate) meta: Vec<u8>,
}

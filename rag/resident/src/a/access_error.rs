use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AccessError {
    /// `offset + len > region_len`, overflow included.
    OutOfBounds { offset: usize, len: usize, region_len: usize },
    /// Domain failure; the text comes from the domain.
    Backend(String),
}

#[cfg(test)]
#[path = "test/access_error.rs"]
mod tests;

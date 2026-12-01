use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ContentCheck {
    Unchanged,
    Changed,
    NoComparableHash,
}

#[cfg(test)]
#[path = "test/content_check.rs"]
mod tests;

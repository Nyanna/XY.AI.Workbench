use std::clone::Clone;
use std::marker::Copy;

/// Borrowed payload for writing.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PayloadRef<'a> {
    pub(crate) vector: &'a [u8],
    pub(crate) meta: &'a [u8],
}

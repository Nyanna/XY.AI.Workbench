use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpdateKind {
    /// Detach the entry from `slot` and remove it from the directory.
    Unbind,
    /// Attach the entry to `slot`; a previous binding is released first.
    Bind,
}

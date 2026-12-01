use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::sync::Arc;

/// Shared immutable bytes; cloning is cheap.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct SharedBytes(pub(crate) Arc<[u8]>);

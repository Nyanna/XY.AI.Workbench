use std::clone::Clone;
use std::default::Default;
use std::marker::Copy;

/// Returns the input unchanged.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct IdentityNormalizer;

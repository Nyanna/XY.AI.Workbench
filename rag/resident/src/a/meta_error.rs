use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use thiserror::Error;
use thiserror::__private21::AsDisplay;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum MetaError {
    #[error("meta truncated: need {needed} bytes, have {have}")]
    Truncated { needed: u64, have: usize },
    #[error("meta has {extra} trailing bytes")]
    Trailing { extra: usize },
    #[error("meta target_file is not valid UTF-8")]
    Utf8,
    #[error("meta version {found} is not supported, expected {expected}")]
    Version { expected: u8, found: u8 },
}

#[cfg(test)]
#[path = "test/meta_error.rs"]
mod tests;

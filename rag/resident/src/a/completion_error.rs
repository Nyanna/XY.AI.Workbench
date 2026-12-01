use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CompletionError {
    /// No index attached; no side effects.
    NoIndexAttached,
    /// The mapping has moved past the batch epoch; only returned by `try_complete`,
    /// without side effects.
    StaleMapping,
}

#[cfg(test)]
#[path = "test/completion_error.rs"]
mod tests;

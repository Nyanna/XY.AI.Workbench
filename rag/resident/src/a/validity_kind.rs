use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ValidityKind {
    Valid,
    NonFinite,
    Degenerate,
    ExceedsMax,
    ExecutionFailed,
}

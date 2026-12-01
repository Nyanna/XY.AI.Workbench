use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LengthMismatch {
    pub(crate) left: usize,
    pub(crate) right: usize,
}

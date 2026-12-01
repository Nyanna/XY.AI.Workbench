use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;

/// Ordinary metadata. Immutable after creation. Not interpreted by this module.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct TaskParams {
    pub(crate) priority: i32,
}

use crate::a::precision::Precision;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Options shared by all operations of a Resident task.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TaskOptions {
    /// Relative performance–precision wish. The default is `Precision::FASTEST`.
    pub precision: Precision,
}

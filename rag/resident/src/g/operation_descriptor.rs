use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

/// Pure description of an operation; usable as a key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct OperationDescriptor {
    pub(crate) kind: OperationKind,
    pub(crate) params: OperationParams,
}

#[cfg(test)]
#[path = "test/operation_descriptor.rs"]
mod tests;

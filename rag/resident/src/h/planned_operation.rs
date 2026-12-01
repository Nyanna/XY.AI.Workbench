use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use std::clone::Clone;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlannedOperation {
    pub(crate) descriptor: OperationDescriptor,
    pub(crate) config: OperationConfig,
}

#[cfg(test)]
#[path = "test/planned_operation.rs"]
mod tests;

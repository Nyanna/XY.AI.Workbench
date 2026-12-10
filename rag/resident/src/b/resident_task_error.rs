use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ResidentTaskError {
    Plan(String),
    Op { kind: OperationKind, device: DeviceKind, reason: String },
    /// Task data or step data violates the operation I/O contract.
    Contract(String),
    Index(String),
    Cancelled,
}

#[cfg(test)]
#[path = "test/resident_task_error.rs"]
mod tests;

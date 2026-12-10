use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::string::String;

pub(crate) fn cpu_op_error(kind: OperationKind, reason: impl Into<String>) -> ResidentTaskError {
    ResidentTaskError::Op { kind, device: DeviceKind::Cpu, reason: reason.into() }
}

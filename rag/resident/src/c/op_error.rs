use crate::a::device_class::DeviceClass;
use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::string::String;
use crate::b::resident_task_error::ResidentTaskError::Op;

pub(crate) fn op_error(
    device: DeviceClass,
    kind: OperationKind,
    reason: impl Into<String>,
) -> ResidentTaskError {
    let device = match device {
        DeviceClass::Cpu => DeviceKind::Cpu,
        DeviceClass::Gpu(_) => DeviceKind::Gpu,
    };
    Op { kind, device, reason: reason.into() }
}

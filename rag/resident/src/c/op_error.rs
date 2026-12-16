use crate::a::device_class::DeviceClass::Cpu;
use crate::a::device_class::DeviceClass::Gpu;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;
use crate::a::device_class::DeviceClass;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;
use std::convert::Into;
use std::string::String;

pub(crate) fn op_error(
    device: DeviceClass,
    kind: OperationKind,
    reason: impl Into<String>,
) -> ResidentTaskError {
    let device = match device {
        Cpu => CpuKind,
        Gpu(_) => GpuKind,
    };
    Op { kind, device, reason: reason.into() }
}

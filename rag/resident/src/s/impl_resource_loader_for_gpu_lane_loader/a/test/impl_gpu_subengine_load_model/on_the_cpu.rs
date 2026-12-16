use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;

/// The failure without the device it happened on.
pub(crate) fn on_the_cpu(error: ResidentTaskError) -> ResidentTaskError {
    match error {
        ResidentTaskError::Op { kind, reason, .. } => {
            ResidentTaskError::Op { kind, device: DeviceKind::Cpu, reason }
        }
        other => other,
    }
}

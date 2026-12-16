use crate::a::device_kind::DeviceKind::Cpu;
use crate::b::resident_task_error::ResidentTaskError::Op;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;

/// The failure without the device it happened on.
pub(crate) fn on_the_cpu(error: ResidentTaskError) -> ResidentTaskError {
    match error {
        Op { kind, reason, .. } => {
            Op { kind, device: Cpu, reason }
        }
        other => other,
    }
}

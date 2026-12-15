use crate::a::device_kind::DeviceKind;
use crate::b::idle_notification::IdleNotification;

pub(crate) fn cpu_idle() -> IdleNotification {
    IdleNotification {
        idle_devices: vec![DeviceKind::CpuKind],
    }
}

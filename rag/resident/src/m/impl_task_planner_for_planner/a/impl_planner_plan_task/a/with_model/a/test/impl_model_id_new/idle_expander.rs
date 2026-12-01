use crate::a::device_kind::DeviceKind;
use crate::b::idle_notification::IdleNotification;

pub(crate) fn idleExpander(devices: &[DeviceKind]) -> IdleNotification {
    IdleNotification {
        idle_devices: devices.to_vec(),
    }
}

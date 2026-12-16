use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;

impl DeviceHandle {
    pub(crate) fn kind(&self) -> DeviceKind {
        match self {
            DeviceHandle::Cpu => DeviceKind::Cpu,
            DeviceHandle::Gpu(_) => DeviceKind::Gpu,
        }
    }
}

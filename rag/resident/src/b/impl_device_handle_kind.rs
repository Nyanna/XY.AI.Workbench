use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;

impl DeviceHandle {
    pub(crate) fn kind(&self) -> DeviceKind {
        match self {
            DeviceHandle::CpuHandle => DeviceKind::CpuKind,
            DeviceHandle::GpuHandle(_) => DeviceKind::GpuKind,
        }
    }
}

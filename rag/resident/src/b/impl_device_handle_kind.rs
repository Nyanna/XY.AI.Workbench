use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;

impl DeviceHandle {
    pub(crate) fn kind(&self) -> DeviceKind {
        match self {
            CpuHandle => CpuKind,
            GpuHandle(_) => GpuKind,
        }
    }
}

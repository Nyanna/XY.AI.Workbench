use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::c::inner_device::InnerDevice::Gpu;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::gpu_state_device::GpuStateDevice;
use std::ops::Deref;

impl Event {
    pub(crate) fn device(&self) -> DeviceHandle {
        match &*self.inner {
            Gpu(g) => GpuHandle(g.device),
            _ => CpuHandle,
        }
    }
}

use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::gpu_state_device::GpuStateDevice;
use crate::c::inner_device::InnerDevice;
use std::ops::Deref;
use crate::a::device_handle::DeviceHandle::CpuHandle;

impl Event {
    pub(crate) fn device(&self) -> DeviceHandle {
        match &*self.inner {
            InnerDevice::Gpu(g) => DeviceHandle::GpuHandle(g.device),
            _ => CpuHandle,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_event_device.rs"]
mod tests;

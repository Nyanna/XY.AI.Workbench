use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::gpu_state_device::GpuStateDevice;
use crate::c::inner_device::InnerDevice;
use std::ops::Deref;

impl Event {
    pub(crate) fn device(&self) -> DeviceHandle {
        match &*self.inner {
            InnerDevice::Gpu(g) => DeviceHandle::Gpu(g.device),
            _ => Cpu,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_event_device.rs"]
mod tests;

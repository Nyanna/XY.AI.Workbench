use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::gpu_state_device::GpuStateDevice;
use crate::c::inner_device::InnerDevice;
use crate::a::device_handle::DeviceHandle::Cpu;
use std::ops::Deref;

impl Event {
    pub(crate) fn device(&self) -> DeviceHandle {
        match &*self.inner {
            InnerDevice::Gpu(g) => DeviceHandle::Gpu(g.device),
            _ => Cpu,
        }
    }
}

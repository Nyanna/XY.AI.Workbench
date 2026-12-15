use crate::d::event::Event;
use crate::a::gpu_event_backend::GpuEventBackend;
use crate::b::gpu_state_device::GpuStateDevice;
use crate::c::inner_device::InnerDevice;
use std::boxed::Box;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use crate::c::inner_device::InnerDevice::Gpu;

impl Event {
    pub(crate) fn gpu(device: u32, backend: Box<dyn GpuEventBackend>) -> Event {
        Event {
            inner: Arc::new(
                Gpu(GpuStateDevice {
                    device,
                    backend,
                    completed: AtomicBool::new(false),
                }),
            ),
        }
    }
}

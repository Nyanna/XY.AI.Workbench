use crate::a::gpu_event_backend::GpuEventBackend;
use std::boxed::Box;
use std::sync::atomic::AtomicBool;

#[derive(Debug)]
pub(crate) struct GpuStateDevice {
    pub(crate) device: u32,
    pub(crate) backend: Box<dyn GpuEventBackend>,
    pub(crate) completed: AtomicBool,
}

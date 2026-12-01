use crate::d::event::Event;
use crate::a::lib_tensor::LibTensor;

/// Keeps the result tensor alive until the write event completed.
#[derive(Debug)]
pub(crate) struct GpuWriteTicket {
    #[allow(dead_code)]
    pub(crate) result: LibTensor,
    pub(crate) event: Event,
}

#[cfg(test)]
#[path = "test/gpu_write_ticket.rs"]
mod tests;

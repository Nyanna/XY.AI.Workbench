use crate::d::event::Event;
use crate::e::gpu_write_ticket::GpuWriteTicket;

impl GpuWriteTicket {
    pub(crate) fn event(&self) -> &Event {
        &self.event
    }
}

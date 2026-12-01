use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use std::result::Result;

impl GpuWriteTicket {
    pub(crate) fn is_complete(&self) -> Result<bool, EventError> {
        self.event.is_complete()
    }
}

use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use std::ops::Drop;
use std::result::Result::Ok;

impl Drop for GpuWriteTicket {
    fn drop(&mut self) {
        if !matches!(self.event.is_complete(), Ok(true)) {
            let _ = self.event.wait();
        }
    }
}

use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::c::pending_slot::PendingSlot;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use crate::e::writer_state::WriterState;
use log::warn;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;

impl SegmentWriter {
    /// Applies queued commits in FIFO order; returns the number of slots that became visible.
    pub(crate) fn drain(&self) -> usize {
        let mut st = self.lock();
        let mut applied = 0;
        loop {
            let (slot, event) = match st.queue.front() {
                Some((slot, event)) => (*slot, event.clone()),
                None => break,
            };
            match event.is_complete() {
                Ok(false) => break,
                Ok(true) => {
                    st.queue.pop_front();
                    match self.apply(&mut st, slot) {
                        Ok(()) => applied += 1,
                        Err(e) => {
                            warn!("dropping queued commit of slot {}: {e}", slot.0);
                            st.pending.remove(&slot.0);
                        }
                    }
                }
                Err(e) => {
                    st.queue.pop_front();
                    st.pending.remove(&slot.0);
                    warn!("dropping queued commit of slot {}: {e}", slot.0);
                }
            }
        }
        applied
    }
}

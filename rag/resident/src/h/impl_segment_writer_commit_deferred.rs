use crate::d::write_error::WriteError::NotReserved;
use crate::d::event::Event;
use crate::c::pending_slot::PendingSlot;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use crate::e::writer_state::WriterState;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl SegmentWriter {
    /// Queues the commit; it takes effect in `drain` once `event` is complete.
    pub(crate) fn commit_deferred(
        &self,
        res: &Reservation,
        event: Event,
    ) -> Result<(), WriteError> {
        self.check_owner(res)?;
        let mut st = self.lock();
        match st.pending.get_mut(&res.slot.0) {
            Some(p) if !p.queued => p.queued = true,
            _ => {
                return Err(NotReserved {
                    slot: res.slot,
                });
            }
        }
        st.queue.push_back((res.slot, event));
        Ok(())
    }
}

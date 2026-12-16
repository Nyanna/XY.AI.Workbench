use crate::d::write_error::WriteError::Event as WriteErrorEvent;
use crate::d::write_error::WriteError::NotReady;
use crate::d::write_error::WriteError::NotReserved;
use crate::d::event::Event;
use crate::b::event_error::EventError;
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
    /// Applies the commit immediately; requires a completed transfer event.
    pub(crate) fn commit(&self, res: &Reservation, transfer: &Event) -> Result<(), WriteError> {
        self.check_owner(res)?;
        let mut st = self.lock();
        match st.pending.get(&res.slot.0) {
            Some(p) if !p.queued => {}
            _ => {
                return Err(NotReserved {
                    slot: res.slot,
                });
            }
        }
        match transfer.is_complete() {
            Err(e) => Err(WriteErrorEvent(e)),
            Ok(false) => Err(NotReady),
            Ok(true) => self.apply(&mut st, res.slot),
        }
    }
}

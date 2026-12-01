use crate::b::entry_ref::EntryRef;
use crate::c::pending_slot::PendingSlot;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use std::convert::Into;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl SegmentWriter {
    pub(crate) fn publish(
        &self,
        slot: SlotKernel,
        p: PendingSlot,
        old: Option<SlotKernel>,
    ) -> Result<(), WriteError> {
        if let Some(old) = old {
            self.replaced_write().insert(old.0, p.entry);
            if let Err(e) = self.assignment.unbind(old) {
                self.replaced_write().remove(&old.0);
                return Err(e.into());
            }
        }
        let outcome = self
            .assignment
            .bind(slot, p.entry)
            .and_then(|()| {
                self.states
                    .set_filled(slot, p.tokens)
                    .inspect_err(|_| {
                        let _ = self.assignment.unbind(slot);
                    })
            });
        if let Err(e) = outcome {
            if let Some(old) = old {
                let _ = self.assignment.bind(old, p.entry);
                self.replaced_write().remove(&old.0);
            }
            return Err(e.into());
        }
        Ok(())
    }
}

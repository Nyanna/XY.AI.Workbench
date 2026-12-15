use crate::d::event::Event;
use crate::f::inner_staging::InnerStaging;
use crate::a::slot_id::SlotId;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::slot_state::SlotState::InFlight;

impl StagingRing {
    pub(crate) fn begin_transfer(
        &self,
        slot: SlotId,
        event: Event,
    ) -> Result<(), StagingError> {
        let mut guard = self.lock();
        let seq = guard.next_seq;
        let s = guard.occupied_mut(slot)?;
        s.state = InFlight;
        s.event = Some(event);
        s.seq = seq;
        guard.next_seq += 1;
        self.changed.notify_all();
        Ok(())
    }
}

#[cfg(test)]
#[path = "test/impl_staging_ring_begin_transfer.rs"]
mod tests;

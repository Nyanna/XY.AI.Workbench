use crate::f::inner_staging::InnerStaging;
use crate::a::slot_id::SlotId;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::slot_state::SlotState::Free;

impl StagingRing {
    pub(crate) fn release(&self, slot: SlotId) -> Result<(), StagingError> {
        let mut guard = self.lock();
        let s = guard.occupied_mut(slot)?;
        s.state = Free;
        self.changed.notify_all();
        Ok(())
    }
}

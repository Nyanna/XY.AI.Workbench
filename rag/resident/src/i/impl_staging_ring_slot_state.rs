use crate::f::inner_staging::InnerStaging;
use crate::a::slot_id::SlotId;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::g::staging_ring::StagingRing;
use std::option::Option;

impl StagingRing {
    pub(crate) fn slot_state(&self, slot: SlotId) -> Option<SlotState> {
        let mut guard = self.lock();
        guard.reclaim();
        guard.slots.get(slot.0).map(|s| s.state)
    }
}

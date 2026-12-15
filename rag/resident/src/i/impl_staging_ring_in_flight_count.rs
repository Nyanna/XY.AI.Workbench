use crate::f::inner_staging::InnerStaging;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::g::staging_ring::StagingRing;
use std::cmp::PartialEq;
use std::iter::Iterator;
use crate::a::slot_state::SlotState::InFlight;

impl StagingRing {
    pub(crate) fn in_flight_count(&self) -> usize {
        let mut guard = self.lock();
        guard.reclaim();
        guard.slots.iter().filter(|s| s.state == InFlight).count()
    }
}

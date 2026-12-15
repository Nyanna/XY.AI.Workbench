use crate::f::inner_staging::InnerStaging;
use crate::a::slot_id::SlotId;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::g::staging_ring::StagingRing;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;
use crate::a::slot_state::SlotState::InFlight;

impl StagingRing {
    pub(crate) fn in_flight_slots(&self) -> Vec<SlotId> {
        let mut guard = self.lock();
        guard.reclaim();
        let mut v: Vec<(u64, usize)> = guard
            .slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.state == InFlight)
            .map(|(i, s)| (s.seq, i))
            .collect();
        v.sort();
        v.into_iter().map(|(_, i)| SlotId(i)).collect()
    }
}

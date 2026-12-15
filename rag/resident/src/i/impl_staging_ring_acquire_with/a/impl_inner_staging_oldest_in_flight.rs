use crate::d::event::Event;
use crate::f::inner_staging::InnerStaging;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option;
use crate::a::slot_state::SlotState::InFlight;

impl InnerStaging {
    pub(crate) fn oldest_in_flight(&self) -> Option<(usize, u64, Event)> {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.state == InFlight)
            .min_by_key(|(_, s)| s.seq)
            .and_then(|(i, s)| s.event.clone().map(|e| (i, s.seq, e)))
    }
}

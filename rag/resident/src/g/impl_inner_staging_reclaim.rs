use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::inner_staging::InnerStaging;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use crate::a::slot_state::SlotState::Free;
use crate::a::slot_state::SlotState::InFlight;

impl InnerStaging {
    pub(crate) fn reclaim(&mut self) {
        for slot in self.slots.iter_mut() {
            if slot.state != InFlight {
                continue;
            }
            let done = matches!(
                slot.event.as_ref().map(| e | e.is_complete()), Some(Ok(true))
            );
            if done {
                slot.state = Free;
                slot.event = None;
            }
        }
    }
}

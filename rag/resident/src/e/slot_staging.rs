use crate::d::event::Event;
use crate::b::payload_staging::PayloadStaging;
use crate::a::slot_state::SlotState;
use std::option::Option;

pub(crate) struct SlotStaging {
    pub(crate) state: SlotState,
    pub(crate) event: Option<Event>,
    pub(crate) seq: u64,
    pub(crate) payload: PayloadStaging,
}

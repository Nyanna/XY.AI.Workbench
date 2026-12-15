use crate::f::inner_staging::InnerStaging;
use crate::a::slot_id::SlotId;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::slot_state::SlotState::Occupied;
use crate::d::staging_error::StagingError::InvalidSlot;

impl InnerStaging {
    pub(crate) fn occupied_mut(&mut self, slot: SlotId) -> Result<&mut SlotStaging, StagingError> {
        match self.slots.get_mut(slot.0) {
            Some(s) if s.state == Occupied => Ok(s),
            _ => Err(InvalidSlot),
        }
    }
}

use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::inner_staging::InnerStaging;
use crate::a::slot_id::SlotId;
use crate::e::slot_staging::SlotStaging;
use crate::a::slot_state::SlotState;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use crate::a::transfer_direction::TransferDirection;
use crate::c::transfer_error::TransferError;
use std::cmp::PartialEq;
use std::mem::drop;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::slot_state::SlotState::Free;
use crate::a::slot_state::SlotState::InFlight;
use crate::a::slot_state::SlotState::Occupied;
use crate::d::staging_error::StagingError::Exhausted;
use crate::d::staging_error::StagingError::Transfer;

impl StagingRing {
    pub(crate) fn acquire_with(&self, wait_for_release: bool) -> Result<SlotId, StagingError> {
        let mut guard = self.lock();
        loop {
            guard.reclaim();
            let n = guard.slots.len();
            let candidate = (guard.last + 1) % n;
            if guard.slots[candidate].state == Free {
                guard.slots[candidate].state = Occupied;
                guard.last = candidate;
                return Ok(SlotId(candidate));
            }
            let (idx, seq, event) = match guard.oldest_in_flight() {
                Some(t) => t,
                None if wait_for_release => {
                    guard = self.changed.wait(guard).unwrap_or_else(|p| p.into_inner());
                    continue;
                }
                None => return Err(Exhausted),
            };
            drop(guard);
            let result = event.wait();
            guard = self.lock();
            match result {
                Ok(()) => {
                    let s = &mut guard.slots[idx];
                    if s.state == InFlight && s.seq == seq {
                        s.state = Free;
                        s.event = None;
                    }
                }
                Err(cause) => {
                    return Err(
                        Transfer(TransferError {
                            direction: TransferDirection::H2D,
                            cause,
                        }),
                    );
                }
            }
        }
    }
}

use crate::e::lane::Lane;
use crate::f::lane_slot::LaneSlot;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::TryLockError;
use std::sync::atomic::Ordering;
use std::sync::TryLockError::Poisoned;
use std::sync::TryLockError::WouldBlock;
use std::sync::atomic::Ordering::SeqCst;

impl LaneSlot {
    pub(crate) fn try_take(&self) -> Option<Lane> {
        let mut guard = match self.lane.try_lock() {
            Ok(guard) => guard,
            Err(Poisoned(p)) => p.into_inner(),
            Err(WouldBlock) => return None,
        };
        let lane = guard.take()?;
        self.busy.store(true, SeqCst);
        Some(lane)
    }
}

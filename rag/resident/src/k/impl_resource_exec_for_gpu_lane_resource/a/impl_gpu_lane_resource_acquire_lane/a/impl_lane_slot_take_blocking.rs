use crate::e::lane::Lane;
use crate::f::lane_slot::LaneSlot;
use crate::a::lock::lock;
use std::option::Option::Some;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl LaneSlot {
    pub(crate) fn take_blocking(&self) -> Lane {
        let mut guard = lock(&self.lane);
        loop {
            if let Some(lane) = guard.take() {
                self.busy.store(true, SeqCst);
                return lane;
            }
            guard = self.freed.wait(guard).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

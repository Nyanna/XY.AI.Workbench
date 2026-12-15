use crate::e::lane::Lane;
use crate::f::lane_slot::LaneSlot;
use crate::a::lock::lock;
use std::mem::drop;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl LaneSlot {
    pub(crate) fn give_back(&self, lane: Lane) {
        let mut guard = lock(&self.lane);
        *guard = Some(lane);
        self.busy.store(false, SeqCst);
        drop(guard);
        self.freed.notify_one();
    }
}

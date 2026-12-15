use crate::g::change::Change;
use crate::a::change_error::ChangeError;
use crate::i::change_handle::ChangeHandle;
use crate::b::change_status::ChangeStatus;
use crate::h::entry_kernel::EntryKernel;
use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::f::gap_context::GapContext;
use crate::k::kernel_sync::KernelSync;
use crate::e::lane::Lane;
use crate::i::lane_state::LaneState;
use crate::a::phase_pending::PHASE_PENDING;
use crate::m::impl_kernel_sync_submit::a::sync_error_kernel::SyncErrorKernel;
use crate::f::lane_key::lane_key;
use parking_lot::Mutex;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::atomic::AtomicU8;
use std::sync::atomic::Ordering;
use crate::b::change_status::ChangeStatus::Pending;
use crate::m::impl_kernel_sync_submit::a::sync_error_kernel::SyncErrorKernel::Closed;
use crate::m::impl_kernel_sync_submit::a::sync_error_kernel::SyncErrorKernel::QueueFull;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl KernelSync {
    pub(crate) fn submit(
        &self,
        lane: &Lane,
        change: Change,
    ) -> Result<ChangeHandle, SyncErrorKernel> {
        if self.closed.load(Acquire) {
            return Err(Closed);
        }
        let state = self.lane_state_or_insert(lane_key(lane));
        let reserved = state
            .live
            .try_update(
                AcqRel,
                Acquire,
                |n| { if n < self.capacity { Some(n + 1) } else { None } },
            );
        if reserved.is_err() {
            return Err(QueueFull);
        }
        let (event, signal) = Event::cpu();
        let entry = Arc::new(EntryKernel {
            phase: AtomicU8::new(PHASE_PENDING),
            change: Mutex::new(Some(change)),
            status: Mutex::new(Pending),
            event,
            signal,
            live: state.live.clone(),
        });
        state.queue.push(entry.clone());
        if self.closed.load(Acquire) {
            entry.try_cancel();
            return Err(Closed);
        }
        Ok(ChangeHandle { entry })
    }
}

#[cfg(test)]
#[path = "test/impl_kernel_sync_submit.rs"]
mod tests;

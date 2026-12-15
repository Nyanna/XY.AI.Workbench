use crate::a::change_error::ChangeError;
use crate::b::change_status::ChangeStatus;
use crate::h::entry_kernel::EntryKernel;
use crate::f::gap_context::GapContext;
use crate::a::phase_pending::PHASE_PENDING;
use std::sync::atomic::Ordering;
use crate::b::change_status::ChangeStatus::Cancelled;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl EntryKernel {
    pub(crate) fn try_cancel(&self) -> bool {
        let cancelled = self
            .phase
            .compare_exchange(
                PHASE_PENDING,
                PHASE_CANCELLED,
                AcqRel,
                Acquire,
            )
            .is_ok();
        if cancelled {
            self.live.fetch_sub(1, AcqRel);
            self.change.lock().take();
            self.finish(Cancelled);
        }
        cancelled
    }
}

pub(crate) const PHASE_CANCELLED: u8 = 2;

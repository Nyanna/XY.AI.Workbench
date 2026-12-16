use crate::a::change_error::ChangeError;
use crate::b::change_status::ChangeStatus;
use crate::h::entry_kernel::EntryKernel;
use crate::f::gap_context::GapContext;
use crate::a::phase_pending::PHASE_PENDING;
use std::sync::atomic::Ordering;

impl EntryKernel {
    pub(crate) fn try_cancel(&self) -> bool {
        let cancelled = self
            .phase
            .compare_exchange(
                PHASE_PENDING,
                PHASE_CANCELLED,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok();
        if cancelled {
            self.live.fetch_sub(1, Ordering::AcqRel);
            self.change.lock().take();
            self.finish(ChangeStatus::Cancelled);
        }
        cancelled
    }
}

pub(crate) const PHASE_CANCELLED: u8 = 2;

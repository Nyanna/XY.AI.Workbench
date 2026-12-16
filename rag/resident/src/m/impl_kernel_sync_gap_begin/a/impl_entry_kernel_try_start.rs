use crate::h::entry_kernel::EntryKernel;
use crate::a::phase_pending::PHASE_PENDING;
use std::sync::atomic::Ordering;

impl EntryKernel {
    pub(crate) fn try_start(&self) -> bool {
        let started = self
            .phase
            .compare_exchange(
                PHASE_PENDING,
                PHASE_RUNNING,
                Ordering::AcqRel,
                Ordering::Acquire,
            )
            .is_ok();
        if started {
            self.live.fetch_sub(1, Ordering::AcqRel);
        }
        started
    }
}

pub(crate) const PHASE_RUNNING: u8 = 1;

use std::sync::atomic::Ordering::SeqCst;
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::pending_from_cpu::PendingFromCpu;

impl PendingFromCpu {
    pub(crate) fn calls(&self) -> usize {
        self.calls.load(SeqCst)
    }
}

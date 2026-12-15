use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::pending_from_cpu::PendingFromCpu;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl PendingFromCpu {
    pub(crate) fn calls(&self) -> usize {
        self.calls.load(SeqCst)
    }
}

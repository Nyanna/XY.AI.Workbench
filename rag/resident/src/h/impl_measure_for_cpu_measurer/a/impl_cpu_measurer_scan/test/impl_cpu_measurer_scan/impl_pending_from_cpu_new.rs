#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::pending_from_cpu::PendingFromCpu;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

impl PendingFromCpu {
    pub(crate) fn new(from: usize) -> Arc<Self> {
        Arc::new(PendingFromCpu {
            calls: AtomicUsize::new(0),
            from,
        })
    }
}

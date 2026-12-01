#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::pending_from_cpu::PendingFromCpu;
use crate::a::pending_tasks::PendingTasks;
use std::sync::atomic::Ordering;

impl PendingTasks for PendingFromCpu {
    fn productive_waiting(&self) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst) + 1 >= self.from
    }
}

#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::step_clock_cpu::StepClockCpu;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

impl StepClockCpu {
    pub(crate) fn new(step: u64) -> Arc<Self> {
        Arc::new(StepClockCpu {
            now: AtomicU64::new(0),
            step,
        })
    }
}

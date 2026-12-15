use crate::a::clock::Clock;
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::step_clock_cpu::StepClockCpu;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl Clock for StepClockCpu {
    fn now_ns(&self) -> u64 {
        self.now.fetch_add(self.step, SeqCst)
    }
}

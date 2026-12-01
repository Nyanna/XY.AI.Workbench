use crate::c::combination::Combination;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::pending_from_cpu::PendingFromCpu;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::step_clock_cpu::StepClockCpu;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::combo_cpu::comboCpu;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::measurer::measurer;
use std::clone::Clone;

#[test]
fn long_passes_run_once_and_are_never_checked_between() {
    let pending = PendingFromCpu::new(usize::MAX);
    let m = measurer(1, StepClockCpu::new(1_000_000_000), pending.clone());
    let probe = m.time_probe(&comboCpu("2")).unwrap();
    assert_eq!(probe, TimeProbe::Time(1_000_000_000.0 / 2.0));
    assert_eq!(pending.calls(), 1);
}

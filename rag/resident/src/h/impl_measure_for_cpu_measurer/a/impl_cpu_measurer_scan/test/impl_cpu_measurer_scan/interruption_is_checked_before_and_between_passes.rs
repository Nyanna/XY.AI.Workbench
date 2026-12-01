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
fn interruption_is_checked_before_and_between_passes() {
    let pending = PendingFromCpu::new(usize::MAX);
    let m = measurer(1, StepClockCpu::new(1_000_000), pending.clone());
    assert!(matches!(m.time_probe(& comboCpu("2")).unwrap(), TimeProbe::Time(_)));
    assert_eq!(pending.calls(), 10);
    let pending = PendingFromCpu::new(1);
    let m = measurer(1, StepClockCpu::new(1_000_000), pending.clone());
    assert_eq!(m.time_probe(& comboCpu("2")).unwrap(), TimeProbe::Interrupted);
    assert_eq!(pending.calls(), 1);
    let pending = PendingFromCpu::new(4);
    let m = measurer(1, StepClockCpu::new(1_000_000), pending.clone());
    assert_eq!(m.time_probe(& comboCpu("2")).unwrap(), TimeProbe::Interrupted);
    assert_eq!(pending.calls(), 4);
}

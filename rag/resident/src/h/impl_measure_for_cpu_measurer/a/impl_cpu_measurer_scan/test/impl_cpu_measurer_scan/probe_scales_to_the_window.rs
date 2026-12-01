use crate::c::combination::Combination;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::never_pending::NeverPending;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::step_clock_cpu::StepClockCpu;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::combo_cpu::comboCpu;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::measurer::measurer;
use std::sync::Arc;

#[test]
fn probe_scales_to_the_window() {
    let m = measurer(1, StepClockCpu::new(1_000_000), Arc::new(crate::a::never_pending::NeverPending));
    let probe = m.time_probe(&comboCpu("4")).unwrap();
    assert_eq!(probe, TimeProbe::Time(1_000_000.0 * 10.0 / (10.0 * 4.0)));
}

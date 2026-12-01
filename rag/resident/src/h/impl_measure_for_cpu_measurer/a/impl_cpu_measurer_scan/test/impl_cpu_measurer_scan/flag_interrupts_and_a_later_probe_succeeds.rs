use crate::c::combination::Combination;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::pending_flag::PendingFlag;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::step_clock_cpu::StepClockCpu;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::combo_cpu::comboCpu;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::measurer::measurer;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn flag_interrupts_and_a_later_probe_succeeds() {
    let flag = crate::a::pending_flag::PendingFlag::new();
    let m = measurer(1, StepClockCpu::new(1_000_000), Arc::new(flag.clone()));
    flag.set(true);
    assert_eq!(m.time_probe(& comboCpu("2")).unwrap(), TimeProbe::Interrupted);
    flag.set(false);
    assert!(matches!(m.time_probe(& comboCpu("2")).unwrap(), TimeProbe::Time(_)));
}

use crate::c::combination::Combination;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
use crate::a::pending_flag::PendingFlag;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::step_clock_cpu::StepClockCpu;
use crate::a::time_probe::TimeProbe;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::combo_cpu::comboCpu;
use crate::a::lock::lock;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::measurer::measurer;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::plain_cpu::plainCpu;
use std::sync::Arc;

#[test]
fn warm_up_runs_once_per_combination_and_query_count() {
    let m = plainCpu(1);
    assert!(lock(& m.warmed).is_empty());
    m.deviation(&comboCpu("2")).unwrap();
    assert_eq!(lock(& m.warmed).len(), 1);
    m.deviation(&comboCpu("2")).unwrap();
    m.time_probe(&comboCpu("2")).unwrap();
    assert_eq!(lock(& m.warmed).len(), 1);
    m.time_probe(&comboCpu("3")).unwrap();
    assert_eq!(lock(& m.warmed).len(), 2);
    let flag = crate::a::pending_flag::PendingFlag::new();
    flag.set(true);
    let m = measurer(1, StepClockCpu::new(1_000_000), Arc::new(flag));
    assert_eq!(m.time_probe(& comboCpu("2")).unwrap(), TimeProbe::Interrupted);
    assert_eq!(lock(& m.warmed).len(), 1);
}

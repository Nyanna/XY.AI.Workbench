use crate::d::bench_error::BenchError;
use crate::c::combination::Combination;
use crate::b::cpu_config::CpuConfig;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::b::hooks::Hooks;
use crate::f::measure::Measure;
use crate::e::measure_error::MeasureError;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::combo_cpu::comboCpu;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn invalid_config_is_an_error_not_an_outcome() {
    let m = CpuMeasurer::new(CpuConfig::new(f64::NAN), Hooks::default()).unwrap();
    assert!(
        matches!(m.deviation(& comboCpu("2")),
        Err(MeasureError::Bench(BenchError::InvalidConfig { .. })))
    );
}

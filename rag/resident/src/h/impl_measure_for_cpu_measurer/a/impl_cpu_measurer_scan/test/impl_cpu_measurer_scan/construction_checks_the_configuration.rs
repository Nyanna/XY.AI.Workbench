use crate::g::impl_cpu_measurer_new::a::cpu_docs::CPU_DOCS;
use crate::b::cpu_config::CpuConfig;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::b::hooks::Hooks;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
#[cfg(test)]
use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::impl_cpu_measurer_scan::tests::plain_cpu::plainCpu;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn construction_checks_the_configuration() {
    let mut cfg = CpuConfig::new(0.1);
    cfg.threads = 0;
    assert!(
        matches!(CpuMeasurer::new(cfg, Hooks::default()), Err(MeasureError::Config(_)))
    );
    let mut cfg = CpuConfig::new(0.1);
    cfg.common.window_ns = 0;
    assert!(
        matches!(CpuMeasurer::new(cfg, Hooks::default()), Err(MeasureError::Config(_)))
    );
    let mut cfg = CpuConfig::new(0.1);
    cfg.common.chunk_budget_ns = 0;
    assert!(
        matches!(CpuMeasurer::new(cfg, Hooks::default()), Err(MeasureError::Config(_)))
    );
    assert_eq!(plainCpu(1).workload.config().docs, CPU_DOCS);
}

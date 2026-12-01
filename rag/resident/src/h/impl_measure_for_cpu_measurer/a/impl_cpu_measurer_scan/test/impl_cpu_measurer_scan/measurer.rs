use crate::a::clock::Clock;
use crate::b::cpu_config::CpuConfig;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::b::hooks::Hooks;
use crate::e::measure_error::MeasureError;
use crate::a::pending_tasks::PendingTasks;
use std::sync::Arc;

pub(crate) fn measurer(
    threads: usize,
    clock: Arc<dyn Clock>,
    pending: Arc<dyn PendingTasks>,
) -> CpuMeasurer {
    let mut cfg = CpuConfig::new(1e-3);
    cfg.threads = threads;
    CpuMeasurer::new(cfg, Hooks { clock, pending }).unwrap()
}

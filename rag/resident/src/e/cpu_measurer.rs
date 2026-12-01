use crate::d::background_pool::BackgroundPool;
use crate::b::cpu_config::CpuConfig;
use crate::a::gate_measurement::GateMeasurement;
use crate::b::hooks::Hooks;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
use std::collections::HashSet;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct CpuMeasurer {
    pub(crate) cfg: CpuConfig,
    pub(crate) hooks: Hooks,
    pub(crate) workload: Arc<Workload>,
    pub(crate) pool: BackgroundPool,
    pub(crate) gate: GateMeasurement,
    pub(crate) warmed: Mutex<HashSet<(String, usize)>>,
    pub(crate) references: ReferenceCache,
}

#[cfg(test)]
#[path = "test/cpu_measurer.rs"]
mod tests;

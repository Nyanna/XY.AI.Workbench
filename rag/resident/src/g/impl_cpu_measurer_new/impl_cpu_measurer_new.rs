use crate::d::background_pool::BackgroundPool;
use crate::d::bench_error::BenchError;
use crate::g::impl_cpu_measurer_new::a::cpu_docs::CPU_DOCS;
use crate::b::cpu_config::CpuConfig;
use crate::e::cpu_measurer::CpuMeasurer;
use crate::a::gate_measurement::GateMeasurement;
use crate::b::hooks::Hooks;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::a::pool_error::PoolError;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::e::measure_error::MeasureError::Compute;
use crate::e::measure_error::MeasureError::Config;
use std::collections::HashSet;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;

impl CpuMeasurer {
    pub(crate) fn new(cfg: CpuConfig, hooks: Hooks) -> Result<Self, MeasureError> {
        if cfg.threads == 0 {
            return Err(Config("threads must be at least 1".to_string()));
        }
        cfg.common.validate_timing()?;
        let mut wc = WorkloadConfig::new(cfg.seed);
        wc.docs = CPU_DOCS;
        let workload = Arc::new(Workload::build(wc)?);
        let pool = BackgroundPool::new(POOL_NAME, cfg.threads)
            .map_err(|e| Compute(
                format!("cannot create worker pool: {e}"),
            ))?;
        Ok(CpuMeasurer {
            cfg,
            hooks,
            workload,
            pool,
            gate: GateMeasurement::new(),
            warmed: Mutex::new(HashSet::new()),
            references: ReferenceCache::default(),
        })
    }
}

pub(crate) const POOL_NAME: &str = "measure-cpu";

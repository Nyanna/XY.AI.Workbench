use crate::b::cpu_config::CpuConfig;
use crate::a::measure_config::MeasureConfig;

impl CpuConfig {
    pub(crate) fn new(max_deviation: f64) -> Self {
        CpuConfig {
            common: MeasureConfig::new(max_deviation),
            threads: 1,
            seed: DEFAULT_SEED,
        }
    }
}

pub(crate) const DEFAULT_SEED: u64 = 0x5EED_0127;

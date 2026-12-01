use crate::b::cpu_config::CpuConfig;
use crate::c::impl_cpu_config_new::a::default_seed::DEFAULT_SEED;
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

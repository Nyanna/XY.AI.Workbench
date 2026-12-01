use crate::a::measure_config::MeasureConfig;
use std::clone::Clone;

#[derive(Debug, Clone)]
pub(crate) struct CpuConfig {
    pub(crate) common: MeasureConfig,
    /// Number of pool workers; must be at least 1.
    pub(crate) threads: usize,
    pub(crate) seed: u64,
}

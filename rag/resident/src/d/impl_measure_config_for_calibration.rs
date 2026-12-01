use crate::c::calibration_config::CalibrationConfig;
use crate::a::default_top_k::DEFAULT_TOP_K;
use crate::a::measure_config::MeasureConfig;
use std::convert::TryFrom;
use std::time::Duration;

impl MeasureConfig {
    /// Timing and deviation limits taken from a calibration configuration.
    pub(crate) fn for_calibration(config: &CalibrationConfig) -> Self {
        MeasureConfig {
            window_ns: nanos(config.time_window),
            chunk_budget_ns: nanos(config.chunk_budget),
            max_deviation: config.max_deviation,
            top_k: DEFAULT_TOP_K,
        }
    }
}

pub(crate) fn nanos(d: Duration) -> u64 {
    u64::try_from(d.as_nanos()).unwrap_or(u64::MAX)
}

#[cfg(test)]
#[path = "test/impl_measure_config_for_calibration.rs"]
mod tests;

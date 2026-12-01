use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use std::result::Result::Ok;
use std::result::Result;

impl MeasureConfig {
    pub(crate) fn deviation_config(&self) -> Result<DeviationConfig, MeasureError> {
        Ok(DeviationConfig::new(self.max_deviation)?.with_top_k(self.top_k)?)
    }
}

#[cfg(test)]
#[path = "test/impl_measure_config_deviation_config.rs"]
mod tests;

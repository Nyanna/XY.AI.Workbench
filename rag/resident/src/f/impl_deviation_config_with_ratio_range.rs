use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use std::result::Result::Ok;
use std::result::Result;

impl DeviationConfig {
    pub(crate) fn with_ratio_range(mut self, min: f64, max: f64) -> Result<Self, BenchError> {
        self.ratio_min = min;
        self.ratio_max = max;
        self.validate()?;
        Ok(self)
    }
}

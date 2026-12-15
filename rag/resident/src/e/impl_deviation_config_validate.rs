use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::d::bench_error::BenchError::InvalidConfig;

impl DeviationConfig {
    pub(crate) fn validate(&self) -> Result<(), BenchError> {
        let invalid = |what: &str| InvalidConfig { what: what.to_string() };
        if self.max_deviation.is_nan() || self.max_deviation < 0.0 {
            return Err(invalid("max_deviation must be a non-negative number"));
        }
        if !(self.ratio_min <= self.ratio_max) {
            return Err(invalid("ratio_min must not exceed ratio_max"));
        }
        if self.top_k == 0 {
            return Err(invalid("top_k must be at least 1"));
        }
        Ok(())
    }
}

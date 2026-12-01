use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use std::result::Result::Ok;
use std::result::Result;

impl DeviationConfig {
    pub(crate) fn with_top_k(mut self, k: usize) -> Result<Self, BenchError> {
        self.top_k = k;
        self.validate()?;
        Ok(self)
    }
}

#[cfg(test)]
#[path = "test/impl_deviation_config_with_top_k.rs"]
mod tests;

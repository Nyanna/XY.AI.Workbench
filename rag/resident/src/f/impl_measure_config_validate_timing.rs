use crate::a::measure_config::MeasureConfig;
use crate::e::measure_error::MeasureError;
use crate::e::measure_error::MeasureError::Config;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl MeasureConfig {
    pub(crate) fn validate_timing(&self) -> Result<(), MeasureError> {
        if self.window_ns == 0 {
            return Err(
                Config("window_ns must be greater than zero".to_string()),
            );
        }
        if self.chunk_budget_ns == 0 {
            return Err(
                Config(
                    "chunk_budget_ns must be greater than zero".to_string(),
                ),
            );
        }
        Ok(())
    }
}

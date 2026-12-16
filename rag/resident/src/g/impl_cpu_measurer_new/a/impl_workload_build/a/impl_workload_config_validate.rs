use crate::d::bench_error::BenchError;
use crate::a::workload_config::WorkloadConfig;
use crate::d::bench_error::BenchError::InvalidConfig;
use std::convert::TryFrom;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl WorkloadConfig {
    pub(crate) fn validate(&self) -> Result<(), BenchError> {
        let invalid = |what: &str| InvalidConfig { what: what.to_string() };
        if self.docs == 0 {
            return Err(invalid("docs must be at least 1"));
        }
        if self.dim == 0 {
            return Err(invalid("dim must be at least 1"));
        }
        if self.max_queries == 0 {
            return Err(invalid("max_queries must be at least 1"));
        }
        if self.top_k == 0 {
            return Err(invalid("top_k must be at least 1"));
        }
        if u32::try_from(self.docs).is_err() {
            return Err(invalid("docs must fit in u32"));
        }
        if u32::try_from(self.dim).is_err() {
            return Err(invalid("dim must fit in u32"));
        }
        Ok(())
    }
}

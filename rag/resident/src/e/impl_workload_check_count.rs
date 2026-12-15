use crate::d::bench_error::BenchError;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::d::bench_error::BenchError::TooManyQueries;

impl Workload {
    pub(crate) fn check_count(&self, n_queries: usize) -> Result<(), BenchError> {
        if n_queries > self.config.max_queries {
            return Err(TooManyQueries {
                requested: n_queries,
                max: self.config.max_queries,
            });
        }
        Ok(())
    }
}

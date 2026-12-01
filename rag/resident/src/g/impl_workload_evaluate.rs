use crate::c::assessment::Assessment;
use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::f::assess::assess::assess;
use crate::e::execution_failed::execution_failed;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl Workload {
    pub(crate) fn evaluate(
        &self,
        n_queries: usize,
        candidate: Result<&[f32], String>,
        cfg: &DeviationConfig,
    ) -> Result<Assessment, BenchError> {
        self.check_count(n_queries)?;
        match candidate {
            Err(text) => Ok(execution_failed(text)),
            Ok(c) => {
                let reference = self.reference_scores(n_queries)?;
                Ok(assess(&reference, c, self.config.docs, cfg))
            }
        }
    }
}

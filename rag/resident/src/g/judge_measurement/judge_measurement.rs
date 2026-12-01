use crate::c::assessment::Assessment;
use crate::d::bench_error::BenchError;
use crate::a::deviation_config::DeviationConfig;
use crate::c::deviation_outcome::DeviationOutcome;
use crate::e::measure_error::MeasureError;
use crate::a::reference_cache::ReferenceCache;
use crate::c::workload::Workload;
use crate::a::workload_config::WorkloadConfig;
use crate::f::assess::assess::assess;
use crate::e::execution_failed::execution_failed;
use crate::g::judge_measurement::a::outcome_of::outcome_of;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

/// Judges a candidate score matrix against the cached reference.
pub(crate) fn judgeMeasurement(
    workload: &Workload,
    references: &ReferenceCache,
    cfg: &DeviationConfig,
    n: usize,
    candidate: Result<&[f32], String>,
) -> Result<DeviationOutcome, MeasureError> {
    let assessment = match candidate {
        Err(text) => execution_failed(text),
        Ok(scores) => {
            let reference = references.get(workload, n)?;
            assess(&reference, scores, workload.config().docs, cfg)
        }
    };
    Ok(outcome_of(assessment))
}

#[cfg(test)]
#[path = "test/judge_measurement.rs"]
mod tests;

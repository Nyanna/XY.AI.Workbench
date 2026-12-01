use crate::a::d_type::DType;
use crate::a::metric::Metric;
use crate::a::precision::Precision;
use crate::a::precision_error::PrecisionError;
use crate::a::score_transform::ScoreTransform;
use crate::a::scoring::Scoring;
use crate::d::plan_scoring::a::scoring_plan::ScoringPlan;
use crate::d::plan_scoring::a::dtype_for::dtype_for;
use crate::d::plan_scoring::a::metric_for::metric_for;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn planScoring(
    scoring: Scoring,
    precision: Precision,
) -> Result<ScoringPlan, PrecisionError> {
    let dtype = dtype_for(precision)?;
    let (metric, transform) = metric_for(scoring);
    Ok(ScoringPlan {
        metric,
        transform,
        dtype,
    })
}

#[cfg(test)]
#[path = "test/plan_scoring.rs"]
mod tests;

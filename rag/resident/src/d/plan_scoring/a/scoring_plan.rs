use crate::a::d_type::DType;
use crate::a::metric::Metric;
use crate::a::score_transform::ScoreTransform;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ScoringPlan {
    pub(crate) metric: Metric,
    pub(crate) transform: ScoreTransform,
    pub(crate) dtype: DType,
}

#[cfg(test)]
#[path = "test/scoring_plan.rs"]
mod tests;

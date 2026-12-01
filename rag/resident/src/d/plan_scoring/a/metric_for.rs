use crate::a::metric::Metric;
use crate::a::score_transform::ScoreTransform;
use crate::a::scoring::Scoring;

/// Cosine maps to `Dot` because encoder output is L2-normalized.
pub(crate) fn metric_for(scoring: Scoring) -> (Metric, ScoreTransform) {
    match scoring {
        Scoring::Cosine | Scoring::DotProduct => (Metric::Dot, ScoreTransform::Identity),
        Scoring::NegEuclidean => (Metric::NegL2Sq, ScoreTransform::NegRoot),
    }
}

#[cfg(test)]
#[path = "test/metric_for.rs"]
mod tests;

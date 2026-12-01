use crate::a::metric::Metric;
use crate::a::score_transform::ScoreTransform;
use crate::a::scoring::Scoring;
use crate::d::plan_scoring::a::metric_for::metric_for;

#[test]
fn scoring_maps_to_metric_and_transform() {
    assert_eq!(metric_for(Scoring::Cosine), (Metric::Dot, ScoreTransform::Identity));
    assert_eq!(metric_for(Scoring::DotProduct), (Metric::Dot, ScoreTransform::Identity));
    assert_eq!(metric_for(Scoring::NegEuclidean), (Metric::NegL2Sq, ScoreTransform::NegRoot));
}

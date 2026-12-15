use crate::a::d_type::DType;
use crate::a::metric::Metric;
use crate::a::precision_error::PrecisionError;
use crate::a::score_transform::ScoreTransform;
use crate::a::scoring::Scoring;
use crate::d::plan_scoring::a::scoring_plan::ScoringPlan;
use crate::d::plan_scoring::plan_scoring::planScoring;
use std::result::Result::Err;
use crate::a::scoring::Scoring::Cosine;
use crate::a::scoring::Scoring::NegEuclidean;

#[test]
fn plan_combines_both_mappings() {
    let p = planScoring(NegEuclidean, DType::F16).unwrap();
    assert_eq!(
        p, ScoringPlan { metric : Metric::NegL2Sq, transform : ScoreTransform::NegRoot,
        dtype : DType::F16, }
    );
    let p = planScoring(Cosine, DType::F32).unwrap();
    assert_eq!((p.metric, p.dtype), (Metric::Dot, DType::F32));
    assert_eq!(planScoring(Scoring::Cosine, DType::I64), Err(PrecisionError("I64")));
}

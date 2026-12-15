use crate::a::d_type::DTypeD;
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
    let p = planScoring(NegEuclidean, DTypeD::F16).unwrap();
    assert_eq!(
        p, ScoringPlan { metric : Metric::NegL2Sq, transform : ScoreTransform::NegRoot,
        dtype : DTypeD::F16, }
    );
    let p = planScoring(Cosine, DTypeD::F32).unwrap();
    assert_eq!((p.metric, p.dtype), (Metric::Dot, DTypeD::F32));
    assert_eq!(planScoring(Scoring::Cosine, DTypeD::I64), Err(PrecisionError("I64")));
}

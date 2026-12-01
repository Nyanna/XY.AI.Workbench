use crate::a::precision_error::PrecisionError;
use crate::a::score_transform::ScoreTransform;
use crate::d::plan_scoring::a::scoring_plan::ScoringPlan;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_shareable() {
    fn assert_traits<T: Send + Sync + 'static>() {}
    assert_traits::<ScoreTransform>();
    assert_traits::<ScoringPlan>();
    assert_traits::<PrecisionError>();
}

use crate::b::hint_plan::HintPlan;
use crate::c::plan_hints::plan_hints;
use std::option::Option::Some;

#[test]
fn plan_counts_overlaps_once() {
    let plan = plan_hints(
        &[Some((0, 10)), Some((5, 10)), Some((0, 10)), Some((90, 10))],
    );
    assert_eq!(plan, HintPlan::Scattered(vec![(0, 10), (5, 10), (90, 10)]));
    let plan = plan_hints(
        &[Some((0, 10)), Some((5, 10)), Some((0, 10)), Some((20, 10))],
    );
    assert_eq!(plan, HintPlan::Dense((0, 30)));
}

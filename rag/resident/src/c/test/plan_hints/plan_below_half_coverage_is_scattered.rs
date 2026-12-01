use crate::b::hint_plan::HintPlan;
use crate::c::plan_hints::plan_hints;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn plan_below_half_coverage_is_scattered() {
    let plan = plan_hints(&[Some((1000, 10)), None, Some((0, 10)), Some((1000, 10))]);
    assert_eq!(plan, HintPlan::Scattered(vec![(1000, 10), (0, 10)]));
}

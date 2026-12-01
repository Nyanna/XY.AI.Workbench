use crate::b::hint_plan::HintPlan;
use crate::c::plan_hints::plan_hints;
use std::option::Option::Some;

#[test]
fn plan_half_coverage_is_dense() {
    let plan = plan_hints(&[Some((0, 5)), Some((15, 5))]);
    assert_eq!(plan, HintPlan::Dense((0, 20)));
}

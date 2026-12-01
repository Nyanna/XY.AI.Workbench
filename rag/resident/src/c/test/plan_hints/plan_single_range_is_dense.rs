use crate::b::hint_plan::HintPlan;
use crate::c::plan_hints::plan_hints;
use std::option::Option::Some;

#[test]
fn plan_single_range_is_dense() {
    assert_eq!(plan_hints(& [Some((7, 3))]), HintPlan::Dense((7, 3)));
}

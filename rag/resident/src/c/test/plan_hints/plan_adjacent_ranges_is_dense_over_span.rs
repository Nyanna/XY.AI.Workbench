use crate::b::hint_plan::HintPlan;
use crate::c::plan_hints::plan_hints;
use std::option::Option::Some;

#[test]
fn plan_adjacent_ranges_is_dense_over_span() {
    let plan = plan_hints(&[Some((0, 10)), Some((10, 10))]);
    assert_eq!(plan, HintPlan::Dense((0, 20)));
}

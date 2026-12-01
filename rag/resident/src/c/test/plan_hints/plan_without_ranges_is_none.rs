use crate::b::hint_plan::HintPlan;
use crate::c::plan_hints::plan_hints;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn plan_without_ranges_is_none() {
    assert_eq!(plan_hints(& []), HintPlan::None);
    assert_eq!(plan_hints(& [None, Some((5, 0))]), HintPlan::None);
}

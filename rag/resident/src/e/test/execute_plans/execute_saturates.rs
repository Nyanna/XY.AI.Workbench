use crate::d::load_plan::LoadPlan;
use crate::e::execute_plans::execute_plans;
use std::result::Result::Ok;

#[test]
fn execute_saturates() {
    let plans = vec![LoadPlan::Segments { segments : vec![0], bytes : 1, }; 3];
    let total = execute_plans::<()>(&plans, |_| Ok(u64::MAX - 1));
    assert_eq!(total, Ok(u64::MAX));
}

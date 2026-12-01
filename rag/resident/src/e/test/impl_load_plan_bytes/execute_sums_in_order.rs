use crate::d::load_plan::LoadPlan;
use crate::e::execute_plans::execute_plans;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn execute_sums_in_order() {
    let plans = vec![
        LoadPlan::Gather { entries : vec![1], bytes : 10, }, LoadPlan::Segments {
        segments : vec![0], bytes : 20, },
    ];
    let mut seen = Vec::new();
    let total = execute_plans::<
        (),
    >(
        &plans,
        |p| {
            seen.push(p.bytes());
            Ok(p.bytes() + 1)
        },
    );
    assert_eq!(total, Ok(32));
    assert_eq!(seen, vec![10, 20]);
    assert_eq!(execute_plans::< () > (& [], | _ | Ok(5)), Ok(0));
}

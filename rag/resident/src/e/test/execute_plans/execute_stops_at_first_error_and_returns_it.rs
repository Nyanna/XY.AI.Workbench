use crate::d::load_plan::LoadPlan;
use crate::e::execute_plans::execute_plans;
use crate::d::load_plan::LoadPlan::Segments;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn execute_stops_at_first_error_and_returns_it() {
    let plans: Vec<LoadPlan> = (0..4)
        .map(|i| Segments {
            segments: vec![i],
            bytes: 1,
        })
        .collect();
    let mut calls = 0;
    let result = execute_plans(
        &plans,
        |_| {
            calls += 1;
            if calls == 2 { Err("boom".to_string()) } else { Ok(1) }
        },
    );
    assert_eq!(result, Err("boom".to_string()));
    assert_eq!(calls, 2);
}

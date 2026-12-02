use crate::c::plan_error::PlanError;
use crate::t::resident_plan_error::resident_plan_error;
use crate::t::resident_task_error::ResidentTaskError;

#[test]
fn plan_errors_keep_their_message() {
    let map = resident_plan_error();
    for error in [PlanError::NotStarted, PlanError::EmptyChain, PlanError::UnknownModel {
        model: "m".into(),
    }] {
        assert_eq!(map(&error), ResidentTaskError::Plan(error.to_string()));
    }
}

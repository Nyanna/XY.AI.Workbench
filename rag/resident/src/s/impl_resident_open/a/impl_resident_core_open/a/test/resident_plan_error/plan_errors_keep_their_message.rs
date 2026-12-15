use crate::c::plan_error::PlanError;
use crate::b::resident_task_error::ResidentTaskError;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_plan_error::resident_plan_error;
use std::convert::Into;
use std::ops::Fn;
use std::string::ToString;
use crate::c::plan_error::PlanError::EmptyChain;
use crate::c::plan_error::PlanError::NotStarted;
use crate::c::plan_error::PlanError::UnknownModel;

#[test]
fn plan_errors_keep_their_message() {
    let map = resident_plan_error();
    for error in [NotStarted, EmptyChain, UnknownModel {
        model: "m".into(),
    }] {
        assert_eq!(map(&error), ResidentTaskError::Plan(error.to_string()));
    }
}

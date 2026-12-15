use crate::c::plan_error::PlanError;
use crate::d::plan_error_fn::PlanErrorFn;
use crate::b::resident_task_error::ResidentTaskError;
use std::string::ToString;
use std::sync::Arc;
use crate::b::resident_task_error::ResidentTaskError::Plan;

pub(crate) fn resident_plan_error() -> PlanErrorFn<ResidentTaskError> {
    Arc::new(|error: &PlanError| Plan(error.to_string()))
}

#[cfg(test)]
#[path = "test/resident_plan_error.rs"]
mod tests;

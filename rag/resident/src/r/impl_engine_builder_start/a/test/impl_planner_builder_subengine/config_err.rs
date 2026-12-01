use crate::a::planner_config_error::PlannerConfigError;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn config_err<T>(result: Result<T, PlannerConfigError>) -> PlannerConfigError {
    match result {
        Ok(_) => panic!("expected a configuration error"),
        Err(e) => e,
    }
}

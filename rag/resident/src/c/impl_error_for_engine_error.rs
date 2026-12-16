use crate::b::engine_error::EngineError;
use crate::a::planner_config_error::PlannerConfigError;
use crate::b::engine_error::EngineError::Planner;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for EngineError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Planner(e) => Some(e),
            _ => None,
        }
    }
}

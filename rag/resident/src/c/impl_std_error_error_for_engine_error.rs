use crate::b::engine_error::EngineError;
use crate::a::planner_config_error::PlannerConfigError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for EngineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EngineError::Planner(e) => Some(e),
            _ => None,
        }
    }
}

use crate::a::planner_config_error::PlannerConfigError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EngineError {
    Config { field: &'static str },
    DuplicateIndex(String),
    Planner(PlannerConfigError),
    Subengine { name: String, reason: String },
    Pool(String),
    ShutDown,
    ShutdownFailed(String),
}

#[cfg(test)]
#[path = "test/engine_error.rs"]
mod tests;

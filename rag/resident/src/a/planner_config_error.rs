use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PlannerConfigError {
    DuplicateSubengine(String),
    /// `validate()` failed or the architecture is not in the model registry.
    InvalidModel(String),
    UnknownDefaultModel(String),
    UnknownSubengine(String),
    StartFailed { subengine: String, reason: String },
}

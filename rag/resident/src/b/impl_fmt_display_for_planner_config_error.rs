use crate::a::planner_config_error::PlannerConfigError;
use std::fmt;

impl fmt::Display for PlannerConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlannerConfigError::DuplicateSubengine(n) => {
                write!(f, "doppeltes Subengine: {n}")
            }
            PlannerConfigError::InvalidModel(m) => write!(f, "ungültiges Modell: {m}"),
            PlannerConfigError::UnknownDefaultModel(m) => {
                write!(f, "unbekanntes Standardmodell: {m}")
            }
            PlannerConfigError::UnknownSubengine(n) => {
                write!(f, "unbekanntes Subengine: {n}")
            }
            PlannerConfigError::StartFailed { subengine, reason } => {
                write!(f, "Subengine {subengine} nicht startbar: {reason}")
            }
        }
    }
}

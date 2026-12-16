use crate::a::planner_config_error::PlannerConfigError::DuplicateSubengine;
use crate::a::planner_config_error::PlannerConfigError::InvalidModel;
use crate::a::planner_config_error::PlannerConfigError::StartFailed;
use crate::a::planner_config_error::PlannerConfigError::UnknownDefaultModel;
use crate::a::planner_config_error::PlannerConfigError::UnknownSubengine;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::planner_config_error::PlannerConfigError;
use std::fmt;

impl Display for PlannerConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            DuplicateSubengine(n) => {
                write!(f, "doppeltes Subengine: {n}")
            }
            InvalidModel(m) => write!(f, "ungültiges Modell: {m}"),
            UnknownDefaultModel(m) => {
                write!(f, "unbekanntes Standardmodell: {m}")
            }
            UnknownSubengine(n) => {
                write!(f, "unbekanntes Subengine: {n}")
            }
            StartFailed { subengine, reason } => {
                write!(f, "Subengine {subengine} nicht startbar: {reason}")
            }
        }
    }
}

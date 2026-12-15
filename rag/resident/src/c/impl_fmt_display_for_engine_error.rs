use crate::b::engine_error::EngineError;
use crate::a::planner_config_error::PlannerConfigError;
use std::fmt;
use crate::b::engine_error::EngineError::Config;
use crate::b::engine_error::EngineError::DuplicateIndex;
use crate::b::engine_error::EngineError::Planner;
use crate::b::engine_error::EngineError::Pool;
use crate::b::engine_error::EngineError::ShutDown;
use crate::b::engine_error::EngineError::ShutdownFailed;
use crate::b::engine_error::EngineError::Subengine;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for EngineError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Config { field } => {
                write!(f, "Konfigurationsfehler: Pflichtfeld '{field}' fehlt")
            }
            DuplicateIndex(id) => {
                write!(f, "Index-ID bereits registriert: {id}")
            }
            Planner(e) => write!(f, "{e}"),
            Subengine { name, reason } => {
                write!(f, "Subengine '{name}' konnte nicht erzeugt werden: {reason}")
            }
            Pool(text) => {
                write!(f, "Worker-Pool konnte nicht gestartet werden: {text}")
            }
            ShutDown => write!(f, "Engine ist heruntergefahren"),
            ShutdownFailed(text) => {
                write!(f, "Shutdown fehlgeschlagen: {text}")
            }
        }
    }
}

use crate::b::engine_error::EngineError;
use crate::a::planner_config_error::PlannerConfigError;
use std::fmt;

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Config { field } => {
                write!(f, "Konfigurationsfehler: Pflichtfeld '{field}' fehlt")
            }
            EngineError::DuplicateIndex(id) => {
                write!(f, "Index-ID bereits registriert: {id}")
            }
            EngineError::Planner(e) => write!(f, "{e}"),
            EngineError::Subengine { name, reason } => {
                write!(f, "Subengine '{name}' konnte nicht erzeugt werden: {reason}")
            }
            EngineError::Pool(text) => {
                write!(f, "Worker-Pool konnte nicht gestartet werden: {text}")
            }
            EngineError::ShutDown => write!(f, "Engine ist heruntergefahren"),
            EngineError::ShutdownFailed(text) => {
                write!(f, "Shutdown fehlgeschlagen: {text}")
            }
        }
    }
}

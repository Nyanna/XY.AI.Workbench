use crate::a::resident_error::ResidentError::Engine;
use crate::b::engine_error::EngineError;
use crate::a::resident_error::ResidentError;
use std::string::ToString;

/// A closed engine becomes `ResidentError::ShutDown`, every other engine error `Engine`.
pub(crate) fn resident_engine_error(error: EngineError) -> ResidentError {
    match error {
        EngineError::ShutDown => ResidentError::ShutDown,
        other => Engine(other.to_string()),
    }
}

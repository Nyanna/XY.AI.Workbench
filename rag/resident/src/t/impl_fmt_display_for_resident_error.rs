use crate::t::resident_error::ResidentError;
use std::fmt;

impl fmt::Display for ResidentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResidentError::Config(text) => write!(f, "invalid configuration: {text}"),
            ResidentError::Io { path, source } => {
                write!(f, "I/O error at {}: {source}", path.display())
            }
            ResidentError::Model(text) => write!(f, "model error: {text}"),
            ResidentError::Engine(text) => write!(f, "engine error: {text}"),
            ResidentError::Device(text) => write!(f, "device error: {text}"),
            ResidentError::Index(text) => write!(f, "index error: {text}"),
            ResidentError::Task(text) => write!(f, "task failed: {text}"),
            ResidentError::ShutDown => write!(f, "resident engine is shut down"),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_fmt_display_for_resident_error.rs"]
mod tests;

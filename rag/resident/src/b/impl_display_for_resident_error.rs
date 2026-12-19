use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Config;
use crate::a::resident_error::ResidentError::Device;
use crate::a::resident_error::ResidentError::Engine;
use crate::a::resident_error::ResidentError::Index;
use crate::a::resident_error::ResidentError::Io;
use crate::a::resident_error::ResidentError::Model;
use crate::a::resident_error::ResidentError::ShutDown;
use crate::a::resident_error::ResidentError::Task;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::resident_error::ResidentError::IncompatibleFileIndex;
impl Display for ResidentError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Config(text) => write!(f, "invalid configuration: {text}"),
            Io { path, source } => write!(f, "I/O error at {}: {source}", path.display()),
            Model(text) => write!(f, "model error: {text}"),
            Engine(text) => write!(f, "engine error: {text}"),
            Device(text) => write!(f, "device error: {text}"),
            Index(text) => write!(f, "index error: {text}"),
            Task(text) => write!(f, "task failed: {text}"),
            IncompatibleFileIndex => {
                write!(f, "incompatible file index; rebuild required")
            }
            ShutDown => write!(f, "resident engine is shut down"),
        }
    }
}

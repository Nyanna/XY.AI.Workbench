use std::io;
use std::path::PathBuf;
use std::string::String;

#[derive(Debug)]
pub(crate) enum ResidentError {
    Config(String),
    Io { path: PathBuf, source: io::Error },
    Model(String),
    Engine(String),
    Device(String),
    Index(String),
    Task(String),
    ShutDown,
}

#[cfg(test)]
#[path = "test/resident_error.rs"]
mod tests;

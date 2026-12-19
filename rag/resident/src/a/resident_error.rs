use std::io::Error;
use std::path::PathBuf;
use std::string::String;
#[derive(Debug)]
pub enum ResidentError {
    Config(String),
    Io { path: PathBuf, source: Error },
    Model(String),
    Engine(String),
    Device(String),
    Index(String),
    IncompatibleFileIndex,
    Task(String),
    ShutDown,
}
#[cfg(test)]
#[path = "test/resident_error.rs"]
mod tests;

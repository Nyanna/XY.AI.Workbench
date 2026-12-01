use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum ResidentError {
    Config(String),
    Io { path: PathBuf, source: io::Error },
    Model(String),
    Engine(String),
    Device(String),
    Index(String),
    Task(String),
    ShutDown,
}

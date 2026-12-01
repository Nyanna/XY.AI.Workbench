use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum KernelError {
    Unavailable(String),
    UnknownKernel(String),
    CompileError { log: String },
    ModuleLoadError(String),
    MissingFunction { kernel: String, symbol: String },
}

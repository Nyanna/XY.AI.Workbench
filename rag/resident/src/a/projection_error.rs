use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::option::Option;
use std::path::PathBuf;
use std::string::String;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ProjectionError {
    WeightNameMismatch { name: String },
    IncompatibleShape { tensor: String, actual: Vec<usize>, expected: Vec<usize> },
    IncompatibleDType { tensor: String, dtype: String },
    Load { path: Option<PathBuf>, reason: String },
    InputDimMismatch { expected: usize, actual: usize },
}

#[cfg(test)]
#[path = "test/projection_error.rs"]
mod tests;

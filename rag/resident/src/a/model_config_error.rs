use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ModelConfigError {
    Incompatible { reason: String },
}

#[cfg(test)]
#[path = "test/model_config_error.rs"]
mod tests;

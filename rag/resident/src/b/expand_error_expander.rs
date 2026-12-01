use crate::a::config_error::ConfigError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ExpandErrorExpander {
    ForeignTaskKind { expected: String, got: String },
    UnknownModel { model: String },
    Config(ConfigError),
    ScoringUnavailable { scorer: String },
}

#[cfg(test)]
#[path = "test/expand_error_expander.rs"]
mod tests;

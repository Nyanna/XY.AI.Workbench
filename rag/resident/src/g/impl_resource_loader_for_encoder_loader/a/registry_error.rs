use crate::a::model_config_error::ModelConfigError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use thiserror::Error;
use thiserror::__private21::AsDisplay;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum RegistryError {
    #[error("nicht unterstützte Architektur: {0}")]
    UnsupportedArchitecture(String),
    #[error("{0}")]
    Config(ModelConfigError),
    #[error("Encoder-Laden fehlgeschlagen ({architecture}): {reason}")]
    Load { architecture: String, reason: String },
}

#[cfg(test)]
#[path = "test/registry_error.rs"]
mod tests;

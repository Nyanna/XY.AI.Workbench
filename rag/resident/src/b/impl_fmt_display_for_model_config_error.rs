use crate::a::model_config_error::ModelConfigError;
use std::fmt;
use crate::a::model_config_error::ModelConfigError::Incompatible;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ModelConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Incompatible { reason } => {
                write!(f, "inkompatible Modellkonfiguration: {reason}")
            }
        }
    }
}

use crate::a::model_config_error::ModelConfigError;
use std::fmt;

impl fmt::Display for ModelConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModelConfigError::Incompatible { reason } => {
                write!(f, "inkompatible Modellkonfiguration: {reason}")
            }
        }
    }
}

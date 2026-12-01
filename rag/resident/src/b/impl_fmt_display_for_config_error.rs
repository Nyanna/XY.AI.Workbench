use crate::a::config_error::ConfigError;
use std::fmt;

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::ZeroTopK => f.write_str("top_k muss größer als 0 sein"),
        }
    }
}
